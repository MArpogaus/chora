//! chora-voice: the voice agent of chora (docs/voice.md). The mic goes
//! through a speech gate with Silero VAD; the agent is a chora client
//! with methods, settings and a push-to-talk key.

mod agents;
mod asr;
mod audio;
mod chat;
mod client;
mod coder;
mod config;
mod core;
mod earcon;
#[cfg(test)]
mod fake;
mod gate;
mod health;
mod live;
mod llm;
mod log;
mod mc;
mod pcm;
mod record;
mod replay;
mod scene_clock;
mod speech;
mod tools;
mod tts;
mod vad;
mod words;

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

use crate::{
    audio::{Analyzer, FRAME, Mic, Speaker},
    chat::Chat,
    config::Config,
    core::{Call, Core, Effect, Input, Reply},
    gate::{FRAME_MS, Gate},
    record::Recorder,
    speech::Control,
    tools::Tools,
    vad::Vad,
};
use chora_kit::{settings, words::Language};

use clap::{Parser, Subcommand};
use tokio::sync::{mpsc::UnboundedSender, oneshot};

/// The voice agent of chora.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The client name in chora.
    #[arg(long, default_value = "voice")]
    name: String,
    /// The settings file; $XDG_CONFIG_HOME/chora/chora-voice.yaml without
    /// it.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Print the default settings and exit.
    #[arg(long)]
    print_config: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the speech gate of the settings over a WAV file (24 kHz mono
    /// PCM16) and print the utterances.
    Gate { file: PathBuf },
    /// Replay recordings (`mic.wav`, `events.jsonl`, `labels.txt`)
    /// through the speech and barge-in gates and print the metrics
    /// against the labels.
    Replay {
        #[arg(required = true)]
        dirs: Vec<PathBuf>,
    },
    /// Transcribe a WAV file (24 kHz mono PCM16) with the ASR.
    Asr { file: PathBuf },
    /// Speak a text with the TTS and print the timing of its sentences.
    Tts {
        text: String,
        /// Write the sound to this WAV file instead of playing it.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Speak a text with the TTS, transcribe its sound with the ASR, and
    /// print the latencies.
    Roundtrip {
        #[arg(default_value = "Hallo Chora. Zeig mir bitte die Agenda für heute.")]
        text: String,
    },
    /// Answer one text with the LLM and the tools of `choractl mcp`
    /// (client NAME-mcp), and print the latencies.
    Ask {
        text: String,
        /// Speak the reply with the TTS and the playback command.
        #[arg(long)]
        speak: bool,
        /// Answer each confirmation with yes; else with no.
        #[arg(long)]
        yes: bool,
    },
    /// Print the mic level and the speech probability of the capture
    /// command twice a second, until Ctrl+C.
    Levels,
}

/// The settings, unless their file is broken: the agent fails closed.
/// chora-kit takes the defaults for a broken file, but the user's rules
/// may ask more than the defaults (review 0.9.0-rc.3).
fn unbroken(settings: settings::File<Config>) -> Result<settings::File<Config>, String> {
    match settings.broken() {
        Some(err) => Err(format!(
            "the settings file {} is broken; fix it and start again: {err}",
            settings.file().display()
        )),
        None => Ok(settings),
    }
}

#[allow(
    clippy::print_stdout,
    clippy::expect_used,
    reason = "the subcommands print their results; the defaults serialize"
)]
fn main() -> ExitCode {
    let args = Args::parse();
    log::init(args.command.is_none() && !args.print_config);
    if args.print_config {
        print!(
            "{}",
            serde_saphyr::to_string(&Config::default()).expect("the defaults serialize")
        );
        return ExitCode::SUCCESS;
    }
    let result = settings::File::<Config>::path(args.config.clone(), "chora-voice")
        .and_then(|path| settings::File::load(path, "{}"))
        .and_then(unbroken)
        .and_then(|settings: settings::File<Config>| {
            let config = settings.value.localized();
            match &args.command {
                Some(Command::Gate { file }) => gate(&config, file),
                Some(Command::Replay { dirs }) => {
                    let dirs: Vec<&Path> = dirs.iter().map(AsRef::as_ref).collect();
                    let (lines, _) = replay::run(&config, &dirs)?;
                    println!("{}", lines.join("\n"));
                    Ok(())
                }
                Some(Command::Asr { file }) => live::asr(&config, file),
                Some(Command::Tts { text, out }) => live::tts(&config, text, out.as_deref()),
                Some(Command::Roundtrip { text }) => live::roundtrip(&config, text),
                Some(Command::Ask { text, speak, yes }) => {
                    live::ask(&config, &mcp_name(&args.name), text, *speak, *yes)
                }
                Some(Command::Levels) => live::levels(&config),
                None => {
                    tell_unasked(&config.unasked(), settings.file());
                    run(args.name, settings)
                }
            }
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error(&e);
            ExitCode::FAILURE
        }
    }
}

/// The client name of the tools: the same name as the agent would need
/// the same `hello` flags, and `choractl mcp` keeps its nodes.
fn mcp_name(name: &str) -> String {
    format!("{name}-mcp")
}

/// SIGTERM and SIGINT quit the loop of the agent, which then stops its
/// sub-agents.
async fn quit_on_signal(tx: mpsc::Sender<Input>) {
    use tokio::signal::unix::{SignalKind, signal};
    let (Ok(mut term), Ok(mut int)) = (
        signal(SignalKind::terminate()),
        signal(SignalKind::interrupt()),
    ) else {
        return;
    };
    tokio::select! {
        _ = term.recv() => {}
        _ = int.recv() => {}
    }
    let _ = tx.send(Input::Quit);
}

/// Tells the person once for each version that their own `confirm` list
/// leaves out questions of the default.
fn tell_unasked(unasked: &[String], file: &Path) {
    if unasked.is_empty() {
        return;
    }
    let (count, names) = (unasked.len(), unasked.join(", "));
    settings::tell_once(
        "voice",
        "questions",
        file,
        |file, language| match language {
            Language::En => (
                format!("The voice agent leaves out questions: {count}"),
                format!(
                    "It does not ask before: {names}. Take `confirm` out of {file}, or add them there."
                ),
            ),
            Language::De => (
                format!("Der Sprachassistent lässt Fragen aus: {count}"),
                format!(
                    "Er fragt nicht vor: {names}. Nimm `confirm` aus {file}, oder ergänze sie dort."
                ),
            ),
        },
    );
}

/// Runs the agent until chora stays away or a thread ends.
///
/// `agent_start` spawns its actor on the runtime.
///
/// The sub-agents end with the agent.
fn run(name: String, settings: settings::File<Config>) -> Result<(), String> {
    let config = settings.value.localized();
    log::info(&format!("settings: {}", settings.file().display()));
    let vad = Vad::new().map_err(|e| format!("the VAD model: {e}"))?;
    let net = tokio::runtime::Runtime::new().map_err(|e| format!("tokio: {e}"))?;
    let (tx, rx) = mpsc::channel();
    let mcp = mcp_name(&name);
    let mut tools = Tools::chora(&config, &mcp);
    tools.own.clone_from(&name);
    let harness = config.spawn(&config.coder_cmd);
    let data = coder::data_dir()?;
    let coder = coder::Coder::new(harness, data.clone(), tx.clone());
    coder.set_keys(config.key_envs());
    tools.coder = Some(coder.clone());
    let agents = agents::Agents::new(&config, data, tx.clone());
    tools.agents = Some(agents.clone());
    let physical = tools.physical.clone();
    let mut chat = net.block_on(Chat::start(
        config.clone(),
        mcp,
        tools,
        chat::history_file(),
    ))?;
    chat.settings_file = Some(settings.file().to_path_buf());
    let mut agent = Agent::new(config.clone(), chat, net, tx.clone());
    agent.physical = physical;
    agent.coder = Some(coder);
    agent.agents = Some(agents.clone());
    agent.keep_mute(&name, chora_scene::paths::runtime_subdir("chora-voice"));
    agent.warm();
    agent.net.spawn(quit_on_signal(tx.clone()));
    agent.listen(vad);
    let (emits, emitted) = mpsc::channel();
    agent.mc = Some(mc::start(&name, emits));
    client::start(name, settings, tx, emitted);
    log::info(&format!("started, {:?}", agent.core.state()));
    let result = loop {
        match rx.recv() {
            Ok(Input::Quit) => break Ok(()),
            Ok(Input::AgentCall(tool, args, reply)) => {
                let _runtime = agent.net.enter();
                let _ = reply.send(agents.call(&tool, &args));
            }
            Ok(Input::Claimed(claimed)) => {
                agent.shown_by_a_plugin(claimed);
                agent.report();
            }
            Ok(input) => {
                if let Err(e) = agent.step(input) {
                    break Err(e);
                }
            }
            Err(_) => break Err("an audio thread ended".into()),
        }
    };
    agents.shutdown();
    result
}

/// The core and the actors that run its effects.
struct Agent {
    core: Core,
    mic: Option<Mic>,
    speaker: Speaker,
    recorder: Option<Recorder>,
    /// The network actors: ASR, TTS, LLM and tools.
    net: tokio::runtime::Runtime,
    tx: mpsc::Sender<Input>,
    /// An interim transcription runs; the next interval waits for it.
    interim_busy: Arc<AtomicBool>,
    /// A question waits for a key: the LLM may not inject input, so no
    /// injected click hits a HUD button (`Tools::physical`).
    physical: Arc<AtomicBool>,
    chat: Arc<tokio::sync::Mutex<Chat>>,
    /// The reply in progress: the control of its speech, and its stop
    /// with the words that played.
    reply: Option<(
        UnboundedSender<Control>,
        oneshot::Sender<String>,
        UnboundedSender<String>,
    )>,
    /// The reports to the HUD, and the last reports of the agent and of
    /// its coder.
    mc: Option<mpsc::Sender<mc::Report>>,
    reported: [Option<serde_json::Value>; 2],
    reported_listen: Option<crate::config::Listen>,
    /// The last reports of the sub-agents.
    reported_subs: std::collections::BTreeMap<String, serde_json::Value>,
    /// The state that the indicator shows and its place; none without it.
    dot: Option<(core::State, mc::Place)>,
    /// A plugin that shows the state claimed the indicator: no dot.
    claimed: bool,
    /// The question that waits for its answer.
    question: Option<mc::Report>,
    /// The ASR and the TTS for the health probes.
    probe: tokio::sync::watch::Sender<health::Probed>,
    coder: Option<coder::Coder>,
    agents: Option<agents::Agents>,
    /// The file that exists while the mic is muted.
    mic_off: Option<PathBuf>,
}

impl Agent {
    fn new(
        config: Config,
        chat: Chat,
        net: tokio::runtime::Runtime,
        tx: mpsc::Sender<Input>,
    ) -> Self {
        Self {
            speaker: Speaker::new(config.playback_cmd.clone()),
            recorder: start_recording(&config.record_dir),
            core: Core::new(config),
            mic: None,
            net,
            tx,
            interim_busy: Arc::default(),
            physical: Arc::default(),
            chat: Arc::new(tokio::sync::Mutex::new(chat)),
            reply: None,
            mc: None,
            reported: [None, None],
            reported_listen: None,
            reported_subs: std::collections::BTreeMap::new(),
            dot: None,
            claimed: false,
            question: None,
            probe: tokio::sync::watch::Sender::new([Err(String::new()), Err(String::new())]),
            coder: None,
            agents: None,
            mic_off: None,
        }
    }

    /// Keeps the mute of the mic in a file of `dir`, and mutes the mic when
    /// an agent `name` before left the file: a restart, which systemd does
    /// on its own, turns no microphone on.
    fn keep_mute(&mut self, name: &str, dir: std::io::Result<PathBuf>) {
        let file = match dir {
            Ok(dir) => dir.join(format!("{name}.mic-off")),
            Err(e) => return log::error(&format!("a restart forgets a muted mic: {e}")),
        };
        if file.try_exists().unwrap_or(true) {
            let (reply, _) = mpsc::channel();
            let mic = Some(true);
            let mute = Call::Mute { mic, speaker: None };
            let _ = self.core.handle(Input::Call(mute, reply));
        }
        self.mic_off = Some(file);
    }

    /// Writes or removes the file of [`Self::keep_mute`].
    fn store_mute(&self, mic: bool) {
        let Some(file) = &self.mic_off else {
            return;
        };
        let done = if mic {
            chora_kit::write_file(file, b"")
        } else {
            match std::fs::remove_file(file) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                done => done,
            }
        };
        if let Err(e) = done {
            log::error(&format!("mute: {}: {e}", file.display()));
        }
    }

    /// Starts the mic. The agent is deaf until it knows that the session is
    /// not locked.
    fn listen(&mut self, vad: Vad) {
        let _ = self.core.handle(Input::Locked(true));
        let cmd = self.core.config().capture_cmd.clone();
        self.mic = Some(Mic::start(cmd, Analyzer::new(vad), self.tx.clone()));
    }

    /// Lets the LLM read the prompt; tries again with the backoff of the
    /// LLM until it answers, so that the cache is warm when it is back,
    /// and then says that the agent is ready. Starts the health probes of
    /// the ASR and the TTS.
    fn warm(&self) {
        let config = self.core.config();
        let _ = self.probe.send_replace([config.asr(), config.tts()]);
        self.net.spawn(health::probe(self.probe.subscribe()));
        let (chat, tx) = (self.chat.clone(), self.tx.clone());
        self.net.spawn(async move {
            while !chat.lock().await.warm().await {
                tokio::time::sleep(health::wait("llm")).await;
            }
            let _ = tx.send(Input::Ready);
        });
    }

    /// Runs an input through the core and its effects.
    /// The agent works with the phrases of `reply_language`.
    fn step(&mut self, mut input: Input) -> Result<(), String> {
        match &mut input {
            Input::Settings(config) => **config = config.localized(),
            Input::Code(coder::Event::Done { said, .. }) => {
                *said = self.core.config().code_said(said);
            }
            _ => {}
        }
        self.input(&input);
        for effect in self.core.handle(input) {
            self.effect(effect)?;
        }
        self.report();
        Ok(())
    }

    /// Reports the changes of the agent, its coder and its state for the
    /// indicator to the HUD thread.
    fn report(&mut self) {
        let Some(mc) = &self.mc else {
            return;
        };
        let reports = [Some(self.core.agent()), self.core.coder()];
        for (report, reported) in reports.into_iter().zip(&mut self.reported) {
            if let Some(report) = report
                && Some(&report) != reported.as_ref()
            {
                let _ = mc.send(mc::Report::Agent(report.clone()));
                *reported = Some(report);
            }
        }
        let listen = self.core.config().listen;
        if self.reported_listen.replace(listen) != Some(listen) {
            let _ = mc.send(mc::Report::Listen(listen));
        }
        let subs = self.core.subs();
        for (name, record) in subs {
            if self.reported_subs.get(name) != Some(record) {
                let _ = mc.send(mc::Report::Agent(record.clone()));
            }
        }
        for name in self.reported_subs.keys() {
            if !subs.contains_key(name) {
                let _ = mc.send(mc::Report::Gone(name.clone()));
            }
        }
        self.reported_subs.clone_from(subs);
        let place = self.core.config().indicator.place();
        let dot = place
            .filter(|_| !self.claimed)
            .map(|place| (self.core.indicated(), place));
        if dot != self.dot {
            let _ = mc.send(mc::Report::State(dot));
            self.dot = dot;
        }
    }

    /// What happens to an input before the core gets it.
    fn input(&mut self, input: &Input) {
        match input {
            Input::Frame(frame) => {
                let silence = [0; FRAME];
                let samples = if self.core.mic_off() {
                    &silence[..]
                } else {
                    &frame.samples
                };
                if let Some(r) = &mut self.recorder
                    && let Err(e) = r.mic(samples)
                {
                    log::error(&format!("record: {e}; recording stops"));
                    self.recorder = None;
                }
            }
            Input::Reply(_, Reply::Played { at, pcm }) => {
                if let Some(r) = &mut self.recorder {
                    let ahead = at.saturating_duration_since(std::time::Instant::now());
                    let ahead = usize::try_from(ahead.as_millis()).unwrap_or(0) * 24;
                    let _ = r.played(pcm, ahead);
                }
            }
            Input::Call(Call::Mute { mic: Some(mic), .. }, _) => self.store_mute(*mic),
            Input::Settings(new) => {
                let old = self.core.config();
                if new.capture_cmd != old.capture_cmd
                    && let Some(mic) = &self.mic
                {
                    mic.restart(new.capture_cmd.clone());
                }
                if new.record_dir != old.record_dir {
                    self.recorder = start_recording(&new.record_dir);
                }
                self.speaker.set_cmd(new.playback_cmd.clone());
                self.probe.send_if_modified(|servers| {
                    let new = [new.asr(), new.tts()];
                    std::mem::replace(servers, new.clone()) != new
                });
                let (chat, config) = (self.chat.clone(), (**new).clone());
                self.net.spawn(async move {
                    let mut chat = chat.lock().await;
                    match chat.configure(config) {
                        Ok(true) => drop(chat.warm().await),
                        Ok(false) => {}
                        Err(e) => log::error(&e),
                    }
                });
            }
            _ => {}
        }
    }

    fn effect(&mut self, effect: Effect) -> Result<(), String> {
        match effect {
            Effect::Earcon(kind) => {
                let pcm = kind.pcm(self.core.config().earcon_volume);
                if let Err(e) = self.speaker.play(&pcm) {
                    log::error(&format!("playback: {e}"));
                }
                if let Some(r) = &mut self.recorder {
                    let _ = r.played(&pcm, 0);
                }
            }
            Effect::Mark(event) => {
                if let Some(r) = &mut self.recorder {
                    let _ = r.event(event);
                }
            }
            Effect::Utterance {
                turn,
                pcm,
                speech_ms,
                end_wait_ms,
                awake,
            } => {
                let length_ms = pcm.len() * 1000 / pcm::RATE as usize;
                log::info(&format!(
                    "turn={turn} speech={speech_ms}ms length={length_ms}ms \
                     end_wait={end_wait_ms}ms awake={awake}"
                ));
                self.transcribe(turn, false, pcm);
            }
            Effect::Interim { turn, pcm } => {
                if !self.interim_busy.swap(true, Ordering::SeqCst) {
                    self.transcribe(turn, true, pcm);
                }
            }
            ask @ Effect::Ask { .. } => {
                if matches!(ask, Effect::Ask { say: false, .. }) {
                    self.tell(mc::Report::Unsay);
                }
                self.ask(ask);
            }
            Effect::Stop(played) => {
                self.tell(mc::Report::Unsay);
                if let Some((_, stop, _)) = self.reply.take() {
                    let _ = stop.send(played);
                }
                self.speaker.stop();
            }
            Effect::Inject(text) => drop(self.reply.as_ref().map(|(.., inject)| inject.send(text))),
            Effect::Speech(control) => {
                if let Some((speech, ..)) = &self.reply {
                    let _ = speech.send(control);
                }
            }
            Effect::StopCode => self.stop_code(),
            Effect::AgentPrompt { name, text } => self.to_agent(&name, Some(&text)),
            Effect::AgentCancel(name) => self.to_agent(&name, None),
            Effect::Exit => return Err("chora stays away".into()),
            hud => self.hud(hud),
        }
        Ok(())
    }

    /// Who shows the questions changed while one waits: it goes to the new
    /// one, the plugin that claimed the dot or the own HUD, so that no
    /// question waits unseen. One that the own HUD cannot show waits for the
    /// plugin to come back, or for its time to end.
    fn shown_by_a_plugin(&mut self, claimed: bool) {
        self.claimed = claimed;
        let Some(mc::Report::Confirm {
            id,
            prompt,
            detail,
            keys,
            name,
            ..
        }) = self.question.take()
        else {
            return;
        };
        let physical = keys.is_some();
        let hud = !self.claimed;
        if hud && !mc::fits(&prompt, &detail, keys.as_ref()) {
            self.question = Some(mc::Report::Confirm {
                id,
                prompt,
                detail,
                hud,
                keys,
                name,
            });
            return;
        }
        self.hud(Effect::Confirm {
            id,
            prompt,
            detail,
            physical,
            name,
        });
    }

    /// The effects for the HUD thread: a sentence and the questions.
    /// A plugin that claimed the dot shows the question.
    fn hud(&mut self, effect: Effect) {
        let report = match effect {
            Effect::Say { text, at, len } => mc::Report::Say {
                text,
                at,
                len,
                read: false,
            },
            Effect::Read { text, at, len } => mc::Report::Say {
                text,
                at,
                len,
                read: true,
            },
            Effect::Confirm {
                id,
                prompt,
                detail,
                physical,
                name,
            } => {
                let keys = physical.then(|| self.core.config().confirm_keys.clone());
                if !self.claimed && !mc::fits(&prompt, &detail, keys.as_ref()) {
                    let _ = self.tx.send(Input::Unshowable(id));
                    return;
                }
                if physical {
                    self.physical.store(true, Ordering::Relaxed);
                }
                mc::Report::Confirm {
                    id,
                    prompt,
                    detail,
                    hud: !self.claimed,
                    keys,
                    name,
                }
            }
            Effect::ConfirmDone(id) => {
                self.physical.store(false, Ordering::Relaxed);
                self.question = None;
                mc::Report::ConfirmDone(id)
            }
            _ => return,
        };
        if let mc::Report::Confirm { .. } = report {
            self.question = Some(report.clone());
        }
        self.tell(report);
    }

    fn tell(&self, report: mc::Report) {
        if let Some(mc) = &self.mc {
            let _ = mc.send(report);
        }
    }
}

impl Agent {
    /// Starts the reply of an `Ask` effect; its events go to the core. A
    /// stop ends the turn with the note of the words that played.
    /// The turn starts before a stop can drop it.
    fn ask(&mut self, ask: Effect) {
        let Effect::Ask {
            reply: id,
            text,
            speak,
            ended,
            say,
            voice,
        } = ask
        else {
            return;
        };
        let (chat, tx) = (self.chat.clone(), self.tx.clone());
        let mut config = self.core.config().clone();
        if let Some(voice) = voice.filter(|v| !v.is_empty()) {
            config.voice = voice;
        }
        let speaker = speak.then(|| self.speaker.clone());
        let (speech, control) = tokio::sync::mpsc::unbounded_channel();
        let (stop, mut stopped) = oneshot::channel::<String>();
        let (inject, inbox) = tokio::sync::mpsc::unbounded_channel();
        self.net.spawn(async move {
            let mut chat = tokio::select! {
                chat = chat.lock() => chat,
                _ = &mut stopped => return,
            };
            chat.inbox = Some(inbox);
            let on = |reply| drop(tx.send(Input::Reply(id, reply)));
            let reply = speech::reply(
                &mut chat,
                &config,
                (&text, say),
                speaker.as_ref().map(|s| (s, control)),
                &on,
            );
            let (report, spoken) = tokio::select! {
                biased;
                done = reply => done,
                played = &mut stopped => {
                    chat.cancelled(&played.unwrap_or_default());
                    return;
                }
            };
            let ms = |d: Option<Duration>| d.map_or("-".into(), |d| format!("{}ms", d.as_millis()));
            log::info(&format!(
                "reply={id} llm_first={} tts_first={} first_sound={} tools={}/{}ms \
                 rounds={} outcome={}",
                ms(report.llm_first),
                ms(spoken.tts_first),
                ms(spoken
                    .first_sound
                    .map(|t| t.saturating_duration_since(ended))),
                report.tools,
                report.tools_time.as_millis(),
                report.rounds,
                report.outcome
            ));
            on(Reply::Done(report.reply));
        });
        self.reply = Some((speech, stop, inject));
    }

    /// A prompt for a sub-agent said to it by name; none cancels. The agent
    /// says so when the sub-agent is gone.
    fn to_agent(&self, name: &str, text: Option<&str>) {
        let Some(agents) = &self.agents else { return };
        let answer = match text {
            Some(text) => agents.prompt(name, text),
            None => agents.cancel(name),
        };
        log::info(&answer);
        if answer.starts_with("error") {
            let ended = &self.core.config().phrases.agent_ended;
            let text = ended.replace("{name}", &agents::title(name));
            let voice = String::new();
            let said = agents::Event::Said { voice, text };
            let _ = self.tx.send(Input::Agent(said));
        }
    }

    fn stop_code(&self) {
        let said = self.coder.as_ref().map(coder::Coder::cancel);
        log::info(&format!(
            "code cancel: {}",
            said.as_deref().unwrap_or("no coder")
        ));
    }

    /// Sends `pcm` to the ASR; the text comes back as an input.
    fn transcribe(&self, turn: u64, interim: bool, pcm: Vec<i16>) {
        let config = self.core.config();
        let request = asr::Request::new(config, &projects(config));
        let timeout = Duration::from_secs(config.asr_timeout_s.into());
        let (tx, busy) = (self.tx.clone(), self.interim_busy.clone());
        self.net.spawn(async move {
            let result = asr::transcribe(&request, &pcm, timeout).await;
            if interim {
                busy.store(false, Ordering::SeqCst);
            }
            let _ = tx.send(Input::Transcript {
                turn,
                interim,
                result,
            });
        });
    }
}

/// Starts a recording in `dir`; none for an empty `dir` or on an error.
fn start_recording(dir: &str) -> Option<Recorder> {
    if dir.is_empty() {
        return None;
    }
    let root = expand(dir);
    match Recorder::start(&root) {
        Ok(r) => {
            log::info(&format!("recording to {}", r.dir().display()));
            Some(r)
        }
        Err(e) => {
            log::error(&format!("record: {}: {e}", root.display()));
            None
        }
    }
}

/// The projects of the agents for the prompt of the ASR: those of
/// `agent_projects` and of the inventory.
fn projects(config: &Config) -> Vec<String> {
    let inventory = coder::data_dir().map(|dir| std::fs::read_dir(dir.join("inventory")));
    let inventory = (inventory.into_iter().flatten().flatten().flatten())
        .map(|e| e.file_name().to_string_lossy().into_owned());
    config
        .agent_projects
        .keys()
        .cloned()
        .chain(inventory)
        .collect()
}

/// A leading `~/` is the home directory.
fn expand(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), chora_scene::paths::home()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// `chora-voice gate FILE`: the utterances of a file, with their times.
#[allow(clippy::print_stdout, reason = "the result of the subcommand")]
fn gate(config: &Config, file: &Path) -> Result<(), String> {
    for line in utterances(config, file)? {
        println!("{line}");
    }
    Ok(())
}

/// The gate events of a WAV file, one line each, with the time in s.
fn utterances(config: &Config, file: &Path) -> Result<Vec<String>, String> {
    let (rate, samples) = pcm::read_wav(file).map_err(|e| e.to_string())?;
    if rate != pcm::RATE {
        return Err(format!(
            "{}: {rate} Hz; the gate takes 24000",
            file.display()
        ));
    }
    let vad = Vad::new().map_err(|e| format!("the VAD model: {e}"))?;
    let (mut analyzer, mut gate) = (Analyzer::new(vad), Gate::new(config));
    let mut lines = Vec::new();
    for (i, chunk) in samples.as_chunks::<FRAME>().0.iter().enumerate() {
        let frame = analyzer.frame(chunk.to_vec())?;
        let at = f64::from(u32::try_from(i + 1).unwrap_or(u32::MAX) * FRAME_MS) / 1000.0;
        let line = match gate.push(&frame, true, false) {
            None => continue,
            Some(gate::Event::Onset) => format!("{at:.3} onset"),
            Some(gate::Event::Noise { speech_ms }) => format!("{at:.3} noise speech={speech_ms}ms"),
            Some(gate::Event::End {
                pcm,
                speech_ms,
                end_wait_ms,
            }) => {
                let len = u32::try_from(pcm.len()).unwrap_or(u32::MAX);
                let start = at - f64::from(len) / f64::from(pcm::RATE);
                format!("{at:.3} end from={start:.3} speech={speech_ms}ms end_wait={end_wait_ms}ms")
            }
        };
        lines.push(line);
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::{
        core::State::{self, Listening, Recording, Speaking, Thinking, Transcribing},
        fake,
        gate::Frame,
    };

    /// Review 0.9.0-rc.3: a broken settings file stops the agent with
    /// its name, instead of the defaults.
    #[test]
    fn a_broken_settings_file_fails_closed() {
        let path = chora_kit::testing::TempDir::unmade("chora-voice-broken");
        std::fs::write(&path, "confirm: [").unwrap();
        let settings = settings::File::<Config>::load(path.to_path_buf(), "{}").unwrap();
        let err = unbroken(settings).err().unwrap();
        assert!(err.contains(&path.display().to_string()), "{err}");
        std::fs::write(&path, "earcons: false").unwrap();
        let settings = settings::File::<Config>::load(path.to_path_buf(), "{}").unwrap();
        assert!(!unbroken(settings).unwrap().value.earcons);
        std::fs::remove_file(&path).unwrap();
    }

    /// The frames of a corpus clip from `from` s on, with their speech
    /// probability.
    fn clip(name: &str, from: f64) -> Vec<Frame> {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/corpus")
            .join(name)
            .join("mic.wav");
        let (_, samples) = pcm::read_wav(&file).unwrap();
        let mut analyzer = Analyzer::new(Vad::new().unwrap());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a start time in seconds, turned into a sample offset"
        )]
        let skip = (from * f64::from(pcm::RATE)) as usize / FRAME;
        samples.as_chunks::<FRAME>().0[skip..]
            .iter()
            .map(|c| analyzer.frame(c.to_vec()).unwrap())
            .collect()
    }

    /// The agent with its inputs, and the states it went through.
    struct Run {
        agent: Agent,
        rx: mpsc::Receiver<Input>,
        states: Vec<State>,
    }

    impl Run {
        fn step(&mut self, input: Input) {
            self.agent.step(input).unwrap();
            let state = self.agent.core.state();
            if self.states.last() != Some(&state) {
                self.states.push(state);
            }
        }

        /// Feeds frames at full speed, with the inputs that come.
        fn feed(&mut self, frames: &[Frame]) {
            for frame in frames {
                self.step(Input::Frame(frame.clone()));
                while let Ok(input) = self.rx.try_recv() {
                    self.step(input);
                }
            }
        }

        /// Feeds quiet frames in real time until `done`.
        fn wait(&mut self, what: &str, done: impl Fn(&Core) -> bool) {
            let deadline = Instant::now() + Duration::from_secs(20);
            while !done(&self.agent.core) {
                assert!(Instant::now() < deadline, "{what}: {:?}", self.states);
                let next = Instant::now() + Duration::from_millis(FRAME_MS.into());
                while let Ok(input) = self.rx.recv_timeout(next - Instant::now().min(next)) {
                    self.step(input);
                }
                let quiet = Frame {
                    samples: vec![0; FRAME],
                    prob: 0.0,
                };
                self.step(Input::Frame(quiet));
            }
        }
    }

    /// The agent with the fake servers: the ASR hears a question, a
    /// cancel word and the next question; the LLM answers two of them.
    /// The fake LLM has a context of 4000 tokens.
    /// The short "Stopp." of the clip.
    fn agent() -> (Run, fake::Server) {
        let net = tokio::runtime::Runtime::new().unwrap();
        let texts = &["Wie spät ist es?", "Stopp.", "Und morgen?"];
        let asr = net.block_on(fake::asr(fake::Asr::Seq(texts)));
        let tts = net.block_on(fake::tts(fake::Tts::Speak));
        let llm = net.block_on(fake::llm(vec![
            fake::Reply::Text("Es ist zehn Uhr. Schönen Tag noch."),
            fake::Reply::Text("Morgen ist frei."),
        ]));
        let config = Config {
            asr_url: asr.url,
            tts_url: tts.url,
            llm_url: llm.url.clone(),
            playback_cmd: ["sh", "-c", "cat > /dev/null"].map(Into::into).to_vec(),
            system_prompt: "Du bist ein Test.".into(),
            context_docs: vec![
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/data/corpus/hallo-chora/labels.txt")
                    .display()
                    .to_string(),
            ],
            prompt_file: String::new(),
            barge_in_ms: 128,
            ..Config::default()
        };
        let (tools, _) = tools::tests::fake(0);
        let chat = net
            .block_on(Chat::start(config.clone(), "voice-mcp".into(), tools, None))
            .unwrap();
        let (tx, rx) = mpsc::channel();
        let run = Run {
            agent: Agent::new(config, chat, net, tx),
            rx,
            states: vec![State::Listening],
        };
        (run, llm)
    }

    /// A mute of the mic is the word of the person: systemd restarts the
    /// agent on its own, and the mic stays off until the person turns it
    /// on.
    #[test]
    fn a_restart_keeps_the_mic_muted_until_the_person_turns_it_on() {
        let dir = chora_kit::testing::TempDir::new("chora-voice-mute");
        let start = || {
            let (mut run, _llm) = agent();
            run.agent.keep_mute("voice", Ok(dir.to_path_buf()));
            run
        };
        let mute = |run: &mut Run, mic, speaker| {
            let (reply, _state) = mpsc::channel();
            run.step(Input::Call(Call::Mute { mic, speaker }, reply));
        };
        let muted = |run: &Run| run.agent.core.record()["muted"]["mic"] == true;
        let mut first = start();
        assert!(!muted(&first), "nobody muted it yet");
        mute(&mut first, Some(true), None);
        let mut second = start();
        assert!(muted(&second), "the restart turned the mic on");
        mute(&mut second, None, Some(true));
        assert!(muted(&start()), "a mute of the speaker turned the mic on");
        mute(&mut second, Some(false), None);
        assert!(!muted(&start()), "the person turned it on");
    }

    /// The bar, the chat and the badge follow `voice.state`, so whoever
    /// mutes the mic, a key or a row of the settings, tells them all.
    #[test]
    fn a_mute_goes_out_with_the_state_of_the_agent() {
        let (mut run, _llm) = agent();
        let (mc, reports) = mpsc::channel();
        run.agent.mc = Some(mc);
        run.agent.report();
        let mut told = |mic| {
            let (reply, _state) = mpsc::channel();
            let speaker = None;
            run.step(Input::Call(Call::Mute { mic, speaker }, reply));
            let states = reports.try_iter().filter_map(|report| match report {
                mc::Report::Agent(state) => Some(state["muted"]["mic"].clone()),
                _ => None,
            });
            states.collect::<Vec<_>>()
        };
        assert_eq!(told(None), [false], "the start says that the mic is on");
        assert_eq!(told(Some(true)), [true], "nobody heard of the mute");
        assert_eq!(told(Some(true)).len(), 0, "nothing changed");
        assert_eq!(told(Some(false)), [false]);
    }

    /// Words to a helper whose process has ended went nowhere without a
    /// sign: the agent says that it is gone.
    #[test]
    fn words_to_a_helper_that_is_gone_are_answered() {
        let (mut run, _llm) = agent();
        let data = chora_kit::testing::TempDir::new("chora-voice-gone");
        let tx = run.agent.tx.clone();
        let agents = agents::Agents::new(&Config::default(), data.to_path_buf(), tx);
        run.agent.agents = Some(agents);
        let (name, text) = ("coder".to_owned(), "do this".to_owned());
        let prompt = Effect::AgentPrompt { name, text };
        run.agent.effect(prompt).unwrap();
        let said = run.rx.try_iter().find_map(|input| match input {
            Input::Agent(agents::Event::Said { text, .. }) => Some(text),
            _ => None,
        });
        assert_eq!(said.as_deref(), Some("Coder has ended."));
    }

    /// A recording for replay holds nothing that was said while the mic was
    /// muted, and keeps its time: silence stands there.
    #[test]
    fn a_recording_holds_silence_while_the_mic_is_muted() {
        let (mut run, _llm) = agent();
        let root = chora_kit::testing::TempDir::new("chora-voice-muted-record");
        let recorder = Recorder::start(&root).unwrap();
        let file = recorder.dir().join("mic.wav");
        run.agent.recorder = Some(recorder);
        let mut frame = |mic| {
            let (reply, _state) = mpsc::channel();
            let mic = Some(mic);
            let speaker = None;
            run.step(Input::Call(Call::Mute { mic, speaker }, reply));
            run.step(Input::Frame(Frame {
                samples: vec![7; FRAME],
                prob: 0.0,
            }));
        };
        frame(false);
        frame(true);
        frame(false);
        run.agent.recorder = None;
        let (_, samples) = pcm::read_wav(&file).unwrap();
        let heard: Vec<i16> = samples.chunks(FRAME).map(|frame| frame[0]).collect();
        assert_eq!(heard, [7, 0, 7]);
    }

    /// Without a HUD plugin the dot is the only sign: with a muted mic it
    /// does not wear the color of an agent that listens.
    #[test]
    fn the_dot_of_a_muted_mic_does_not_listen() {
        let (mut run, _llm) = agent();
        let (mc, reports) = mpsc::channel();
        run.agent.mc = Some(mc);
        run.agent.report();
        let mut dot = |mic| {
            let (reply, _state) = mpsc::channel();
            let mic = Some(mic);
            let speaker = None;
            run.step(Input::Call(Call::Mute { mic, speaker }, reply));
            let dots = reports.try_iter().filter_map(|report| match report {
                mc::Report::State(dot) => dot.map(|(state, _)| state),
                _ => None,
            });
            dots.last()
        };
        assert_eq!(dot(false), Some(Listening));
        assert_eq!(dot(true), Some(State::Sleeping));
        assert_eq!(dot(false), Some(Listening));
    }

    /// Review secfix c r1, 2: without a plugin that claimed the
    /// indicator only the own HUD shows the question, and a detail too
    /// long for it is a no at once, never a blind yes by the key; a
    /// short one waits for its answer.
    #[test]
    fn a_question_too_long_for_the_hud_is_refused() {
        let (mut run, _llm) = agent();
        let ask = |detail: String| {
            let (answer, rx) = tokio::sync::oneshot::channel();
            let input = Input::Agent(crate::agents::Event::Ask {
                name: "settings".into(),
                voice: String::new(),
                prompt: "Security setting! Shall I set agent cmd?".into(),
                detail,
                physical: true,
                answer,
            });
            (input, rx)
        };
        let answer = |run: &mut Run, detail: String| {
            let (input, mut rx) = ask(detail);
            run.step(input);
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline {
                if let Ok(yes) = rx.try_recv() {
                    return Some(yes);
                }
                if let Ok(input) = run.rx.recv_timeout(Duration::from_millis(50)) {
                    run.step(input);
                }
            }
            rx.try_recv().ok()
        };
        let long = format!("agent_cmd: [{}]", "x".repeat(5000));
        assert_eq!(answer(&mut run, long), Some(false), "a no at once");
        assert_eq!(answer(&mut run, "agent_cmd: [sh]".into()), None, "it waits");
    }

    /// The HUD host ended with a question on the screen, and the next one
    /// did not hear of it: the person saw no question while the helper
    /// waited. It goes to the one that shows the questions now.
    #[test]
    fn a_question_goes_to_the_next_one_that_shows_it() {
        let (mut run, _llm) = agent();
        let (tx, reports) = mpsc::channel();
        run.agent.mc = Some(tx);
        let claims = |run: &mut Run, claimed: bool| {
            run.agent.shown_by_a_plugin(claimed);
            let shown = reports.try_iter().filter_map(|report| match report {
                mc::Report::Confirm { id, hud, .. } => Some((id, hud)),
                _ => None,
            });
            shown.collect::<Vec<_>>()
        };
        let ask = |id, detail: String| Effect::Confirm {
            id,
            prompt: "Delete the file?".into(),
            detail,
            physical: false,
            name: None,
        };
        run.agent.claimed = true;
        run.agent.hud(ask(1, "notes.txt".into()));
        assert_eq!(claims(&mut run, false), [(1, false), (1, true)]);
        assert_eq!(claims(&mut run, true), [(1, false)]);
        run.agent.hud(Effect::ConfirmDone(1));
        assert_eq!(claims(&mut run, true), [], "an answered one is over");
        run.agent.hud(ask(2, "x".repeat(5000)));
        assert_eq!(claims(&mut run, false), [(2, false)], "it waits");
        assert_eq!(claims(&mut run, true), [(2, false)]);
    }

    /// docs/voice.md section 13: recorded speech through the whole agent
    /// with the fake servers and tools. A question, a barge-in with a
    /// cancel word while the agent speaks, and the next question, whose
    /// request holds the note of the stopped reply.
    #[test]
    fn a_replay_runs_through_the_whole_agent() {
        let (mut run, llm) = agent();
        let (question, stop) = (clip("hallo-chora", 0.0), clip("turns-noise", 3.6));
        run.feed(&question);
        run.wait("the reply speaks", |core| core.state() == State::Speaking);
        run.feed(&stop);
        run.wait("the cancel word stops it", |core| {
            core.state() == State::Listening
        });
        run.feed(&question);
        run.wait("the next reply", |core| {
            core.record()["last_reply"] == "Morgen ist frei." && core.state() == State::Listening
        });
        assert_eq!(
            run.states,
            [
                Listening,
                Recording,
                Transcribing,
                Thinking,
                Speaking,
                Recording,
                Transcribing,
                Listening,
                Recording,
                Transcribing,
                Thinking,
                Speaking,
                Listening
            ]
        );
        let seen = llm.seen.lock().unwrap();
        assert_eq!(seen.len(), 2, "two requests");
        let messages: Vec<(&str, &str)> = seen[1]["messages"].as_array().unwrap()[1..]
            .iter()
            .map(|m| (m["role"].as_str().unwrap(), m["content"].as_str().unwrap()))
            .collect();
        assert_eq!(
            messages,
            [
                ("user", "Wie spät ist es?"),
                ("assistant", "Es ist zehn Uhr."),
                ("user", chat::STOPPED),
                ("user", "Und morgen?"),
            ]
        );
    }

    /// Speech from 1.00 s to 4.04 s; onset after 96 ms of speech.
    #[test]
    fn the_gate_finds_the_one_utterance_of_the_tts_clip() {
        let clip =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/corpus/hallo-chora/mic.wav");
        let lines = utterances(&Config::default(), &clip).unwrap();
        assert_eq!(lines.len(), 2, "{lines:?}");
        let time = |line: &str, key: &str| -> f64 {
            let field = line.split(' ').find_map(|f| f.strip_prefix(key)).unwrap();
            field.parse().unwrap()
        };
        let onset: f64 = lines[0].strip_suffix(" onset").unwrap().parse().unwrap();
        assert!((1.0..1.3).contains(&onset), "{lines:?}");
        let end: f64 = lines[1].split(' ').next().unwrap().parse().unwrap();
        assert!(
            (4.6..5.2).contains(&end),
            "the end after 800 ms of quiet: {lines:?}"
        );
        let from = time(&lines[1], "from=");
        assert!((0.6..1.0).contains(&from), "300 ms of pre-roll: {lines:?}");
    }
}
