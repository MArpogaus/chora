//! The spoken reply: the words of the LLM split into sentences, one TTS
//! socket per sentence (the server does not split), and playback that
//! waits for a buffer, since the TTS can be slower than real time.

use std::time::{Duration, Instant};

use crate::{
    audio::Speaker,
    chat::{self, Chat, Event, Report},
    config::Config,
    core::Reply,
    pcm::RATE,
    tts,
};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

/// The first piece of a reply may end at a comma after this many
/// characters, so the first sound comes sooner.
const FIRST_PIECE: usize = 40;

/// Words before a period that end no sentence.
const ABBREVIATIONS: [&str; 10] = ["z", "b", "d", "h", "bzw", "usw", "ca", "etc", "vgl", "nr"];

/// Groups the streamed words of the LLM into sentences.
#[derive(Default)]
pub struct Splitter {
    buffer: String,
    /// A sentence was given out.
    started: bool,
}

impl Splitter {
    /// Adds words; answers the sentences that they end. A note of the
    /// history that the LLM copied is never spoken: words that may start
    /// one wait.
    pub fn push(&mut self, words: &str) -> Vec<String> {
        self.buffer.push_str(words);
        self.buffer = chat::strip_notes(&self.buffer);
        let mut out = Vec::new();
        loop {
            let safe = self.buffer.len() - chat::note_start(&self.buffer);
            let Some(end) = self.boundary(&self.buffer[..safe]) else {
                break;
            };
            let rest = self.buffer.split_off(end);
            let sentence = std::mem::replace(&mut self.buffer, rest);
            self.give(&sentence, &mut out);
        }
        out
    }

    /// The rest, when the words end.
    pub fn finish(&mut self) -> Option<String> {
        let mut out = Vec::new();
        let rest = chat::strip_notes(&std::mem::take(&mut self.buffer));
        self.give(&rest, &mut out);
        out.pop()
    }

    /// The TTS would read the marks of markdown aloud.
    fn give(&mut self, text: &str, out: &mut Vec<String>) {
        let text: String = text.chars().filter(|c| !"*#`_".contains(*c)).collect();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            self.started = true;
            out.push(text);
        }
    }

    /// The end of the first sentence in the buffer: after `.!?;` and a
    /// space, or at a line break. A colon ends none: it stands in inline
    /// code too ("set `modifier: Alt`", review 0.9.0-rc.3).
    /// The first piece may end at a comma.
    fn boundary(&self, text: &str) -> Option<usize> {
        let mut chars = text.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if c == '\n' {
                return Some(i + 1);
            }
            let next = chars.peek().map(|&(_, n)| n);
            if ".!?;".contains(c) && next.is_some_and(char::is_whitespace) {
                let word = text[..i].rsplit(char::is_whitespace).next().unwrap_or("");
                let word = word.rsplit('.').next().unwrap_or(word).to_lowercase();
                let number = !word.is_empty() && word.chars().all(|c| c.is_ascii_digit());
                if c != '.' || !(number || ABBREVIATIONS.contains(&word.as_str())) {
                    return Some(i + 1);
                }
            }
        }
        if self.started {
            return None;
        }
        let comma = text
            .char_indices()
            .skip(FIRST_PIECE)
            .find(|&(i, c)| c == ',' && text[i + 1..].starts_with(char::is_whitespace));
        comma.map(|(i, _)| i + 1)
    }
}

/// What the speech of a reply did.
#[derive(Debug, Default)]
pub struct Spoken {
    /// The first sound went to the player.
    pub first_sound: Option<Instant>,
    /// From the request of the first sentence to its first PCM.
    pub tts_first: Option<Duration>,
    pub sentences: usize,
    pub errors: usize,
}

/// What the speech asks of the player.
#[derive(Debug, PartialEq)]
pub enum Out {
    /// PCM that plays from `at`, after the sound before.
    Pcm { at: Instant, pcm: Vec<i16> },
    /// A sentence: its sound starts at `at` and lasts `len`.
    Said {
        text: String,
        at: Instant,
        len: Duration,
    },
    /// A sentence that the TTS gave no sound: its turn is at `at`.
    Unsaid { text: String, at: Instant },
    /// Stops the sound at once: a barge-in.
    Stop,
    /// The TTS failed for a sentence.
    Failed,
}

/// A barge-in pauses the speech; the agent then resumes it from the cut
/// sentence, or after it with `skip`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    Pause,
    Resume {
        skip: bool,
    },
    /// The question with this prompt got its answer: its sentence stops
    /// at once, also its sound, and never plays again. The other
    /// sentences go on.
    Cancel(String),
}

/// A piece of the TTS for the player.
enum Piece {
    Start(String),
    Pcm(Vec<i16>),
    Failed,
    Done,
}

/// A sentence in the player.
struct Sent {
    text: String,
    pcm: Vec<i16>,
    done: bool,
    /// The samples that went to the player.
    written: usize,
    /// When its sound starts.
    at: Option<Instant>,
    said: bool,
    skip: bool,
}

fn duration(samples: usize) -> Duration {
    let samples = u64::try_from(samples).unwrap_or(u64::MAX);
    Duration::from_micros(samples * 1_000_000 / u64::from(RATE))
}

/// Asks the TTS for each sentence, one socket after the other; a TTS
/// error skips its sentence. While the TTS is down, a sentence before
/// the end of its backoff skips without a try.
async fn fetch(
    config: &Config,
    mut sentences: UnboundedReceiver<String>,
    tx: UnboundedSender<Piece>,
    spoken: &mut Spoken,
) {
    while let Some(sentence) = sentences.recv().await {
        crate::log::debug(&format!("say: chars={}", sentence.chars().count()));
        let _ = tx.send(Piece::Start(sentence.clone()));
        let (events, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let asked = Instant::now();
        let feed = async {
            let mut first = None;
            while let Some(event) = rx.recv().await {
                if let tts::Event::Audio(pcm) = event {
                    first.get_or_insert_with(|| asked.elapsed());
                    let _ = tx.send(Piece::Pcm(pcm));
                }
            }
            first
        };
        let tried = crate::health::ready("tts");
        let speak = async {
            if !tried {
                return Err("down, waiting for the backoff".to_owned());
            }
            tts::speak(config, &sentence, events).await
        };
        let (result, first) = tokio::join!(speak, feed);
        if let Err(e) = &result {
            crate::log::error(&format!("tts: {e}"));
            if tried {
                crate::health::down("tts", e);
            }
            spoken.errors += 1;
            let _ = tx.send(Piece::Failed);
        } else {
            crate::health::ok("tts");
        }
        let _ = tx.send(Piece::Done);
        if spoken.sentences == 0 {
            spoken.tts_first = first;
        }
        spoken.sentences += 1;
    }
}

/// The player side of `speak`.
struct Player<F> {
    out: F,
    sents: Vec<Sent>,
    /// The first sentence that is not all written.
    next: usize,
    /// When the sound written so far ends.
    end: Instant,
    buffer: usize,
    paused: bool,
    first_sound: Option<Instant>,
    /// Prompts of answered questions whose sentence has not started.
    cancelled: Vec<String>,
}

impl<F: FnMut(Out)> Player<F> {
    fn piece(&mut self, piece: Piece) {
        match piece {
            Piece::Start(text) => self.sents.push(Sent {
                skip: self
                    .cancelled
                    .iter()
                    .position(|c| *c == text)
                    .is_some_and(|i| {
                        self.cancelled.remove(i);
                        true
                    }),
                text,
                pcm: Vec::new(),
                done: false,
                written: 0,
                at: None,
                said: false,
            }),
            Piece::Pcm(pcm) => {
                if let Some(s) = self.sents.last_mut() {
                    s.pcm.extend(pcm);
                }
            }
            Piece::Done => {
                if let Some(s) = self.sents.last_mut() {
                    s.done = true;
                }
            }
            Piece::Failed => (self.out)(Out::Failed),
        }
    }

    /// Writes what may play: once `buffer` samples or the whole sentence
    /// are there, and again so after the sound ran dry.
    fn pump(&mut self) {
        if self.paused {
            return;
        }
        let now = Instant::now();
        let waiting: usize = self.sents[self.next..]
            .iter()
            .filter(|s| !s.skip)
            .map(|s| s.pcm.len() - s.written)
            .sum();
        let whole = self.sents.get(self.next).is_some_and(|s| s.done);
        if now >= self.end && waiting < self.buffer && !whole {
            return;
        }
        while let Some(s) = self.sents.get_mut(self.next) {
            if !s.skip && s.written < s.pcm.len() {
                let at = self.end.max(now);
                s.at.get_or_insert(at);
                let pcm = s.pcm[s.written..].to_vec();
                s.written = s.pcm.len();
                self.end = at + duration(pcm.len());
                self.first_sound.get_or_insert(now);
                (self.out)(Out::Pcm { at, pcm });
            }
            if !s.done {
                return;
            }
            if let (false, false, Some(at)) = (s.skip, s.said, s.at) {
                s.said = true;
                let (text, len) = (s.text.clone(), duration(s.pcm.len()));
                (self.out)(Out::Said { text, at, len });
            } else if !s.skip && !s.said {
                let (text, at) = (s.text.clone(), self.end.max(now));
                (s.said, s.at) = (true, Some(at));
                (self.out)(Out::Unsaid { text, at });
            }
            self.next += 1;
        }
    }

    /// The cut sentence and those after it play again.
    fn control(&mut self, control: Control) {
        match control {
            Control::Pause if !self.paused => {
                self.paused = true;
                (self.out)(Out::Stop);
                let now = Instant::now();
                let cut = self
                    .sents
                    .iter()
                    .position(|s| !s.skip && s.at.is_none_or(|at| at + duration(s.written) > now))
                    .unwrap_or(self.sents.len());
                for s in &mut self.sents[cut..] {
                    (s.written, s.at, s.said) = (0, None, false);
                }
                self.next = cut;
                self.end = now;
            }
            Control::Resume { skip } if self.paused => {
                self.paused = false;
                if skip && let Some(s) = self.sents.get_mut(self.next) {
                    s.skip = true;
                }
            }
            Control::Cancel(text) => self.cancel(text),
            _ => {}
        }
    }

    /// Drops the last sentence `text` that has not played to its end, or
    /// the one that is yet to come (ponytail: an earlier equal prompt
    /// that played decides "nothing to drop").
    /// As a pause: the sound stops, what was written after it plays
    /// again.
    fn cancel(&mut self, text: String) {
        let now = Instant::now();
        let over = |s: &Sent| s.done && s.at.is_some_and(|at| at + duration(s.pcm.len()) <= now);
        let Some(i) = self.sents.iter().rposition(|s| s.text == text) else {
            self.cancelled.push(text);
            return;
        };
        if self.sents[i].skip || over(&self.sents[i]) {
            return;
        }
        let sounding = self.sents[i].written > 0;
        self.sents[i].skip = true;
        if !sounding || self.paused {
            return;
        }
        (self.out)(Out::Stop);
        let cut = (self.sents.iter())
            .position(|s| !s.skip && s.at.is_none_or(|at| at + duration(s.written) > now))
            .unwrap_or(self.sents.len());
        for s in &mut self.sents[cut..] {
            (s.written, s.at, s.said) = (0, None, false);
        }
        self.next = cut;
        self.end = now;
    }

    fn written(&self) -> bool {
        self.next == self.sents.len()
    }
}

/// Speaks the sentences as they come, one TTS socket after the other,
/// and hands the sound to `out`. Playback starts once
/// `playback_buffer_ms` of sound or the whole sentence is there, and
/// again so after it ran dry. A pause stops the sound; the resume plays
/// the cut sentence again or skips it. Ends when the sound ends.
///
/// A pause whose control is gone: the reply ends with its
/// stop.
pub async fn speak(
    config: &Config,
    sentences: UnboundedReceiver<String>,
    mut control: UnboundedReceiver<Control>,
    out: impl FnMut(Out),
) -> Spoken {
    let mut spoken = Spoken::default();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let mut player = Player {
        out,
        sents: Vec::new(),
        next: 0,
        end: Instant::now(),
        buffer: usize::try_from(config.playback_buffer_ms * RATE / 1000).unwrap_or(usize::MAX),
        paused: false,
        first_sound: None,
        cancelled: Vec::new(),
    };
    let play = async {
        let (mut fetching, mut controlled) = (true, true);
        loop {
            player.pump();
            let ended = !fetching && player.written() && !player.paused;
            if ended && Instant::now() >= player.end {
                return;
            }
            tokio::select! {
                piece = rx.recv(), if fetching => match piece {
                    Some(piece) => player.piece(piece),
                    None => fetching = false,
                },
                c = control.recv(), if controlled => match c {
                    Some(c) => player.control(c),
                    None => controlled = false,
                },
                () = tokio::time::sleep_until(player.end.into()), if ended => {}
                else => std::future::pending::<()>().await,
            }
        }
    };
    tokio::join!(fetch(config, sentences, tx, &mut spoken), play);
    spoken.first_sound = player.first_sound;
    spoken
}

/// Runs a turn of `chat` and speaks its sentences and confirmation
/// prompts through the speaker of `voice`; without it, or without the
/// sound of a sentence, the screen shows the sentence. The control of
/// `voice` pauses and resumes the speech. `on` gets the events for the
/// core. With `say`, the turn says `text` without the LLM, and the
/// history gets it as an answer.
pub async fn reply(
    chat: &mut Chat,
    config: &Config,
    (text, only_say): (&str, bool),
    voice: Option<(&Speaker, UnboundedReceiver<Control>)>,
    on: &(impl Fn(Reply) + Sync),
) -> (Report, Spoken) {
    let (speaker, control) = voice.unzip();
    let control = control.unwrap_or_else(|| tokio::sync::mpsc::unbounded_channel().1);
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let turn = async {
        let tx = tx;
        let at = Instant::now;
        let say = |text: String| match speaker {
            Some(_) => drop(tx.send(text)),
            None => on(Reply::Unsaid { text, at: at() }),
        };
        if only_say {
            return chat.said(text, say);
        }
        chat.turn(text, &|event| match event {
            Event::Sentence(sentence) => say(sentence),
            event => {
                if let Event::Confirm { prompt, .. } = &event
                    && speaker.is_some()
                {
                    say(prompt.clone());
                }
                on(Reply::Chat(event));
            }
        })
        .await
    };
    let mut player = None;
    let out = |out| {
        let Some(speaker) = speaker else {
            return;
        };
        match out {
            Out::Pcm { at, pcm } => {
                on(Reply::Played {
                    at,
                    pcm: pcm.clone(),
                });
                if player.is_none() {
                    player = speaker
                        .stream()
                        .map_err(|e| crate::log::error(&format!("playback: {e}")))
                        .ok();
                }
                if let Some(player) = &player {
                    let _ = player.send(pcm);
                }
            }
            Out::Said { text, at, len } => on(Reply::Said { text, at, len }),
            Out::Unsaid { text, at } => on(Reply::Unsaid { text, at }),
            Out::Failed => on(Reply::Failed),
            Out::Stop => {
                player = None;
                speaker.stop();
            }
        }
    };
    tokio::join!(turn, speak(config, rx, control, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;

    fn split(pieces: &[&str]) -> Vec<String> {
        let mut splitter = Splitter::default();
        let mut out: Vec<String> = pieces.iter().flat_map(|p| splitter.push(p)).collect();
        out.extend(splitter.finish());
        out
    }

    #[test]
    fn the_splitter_ends_sentences_but_not_dates_and_abbreviations() {
        assert_eq!(
            split(&[
                "Hallo",
                " Marcel. Heute ist der 3. Okt",
                "ober, z. B. ",
                "ein Tag! Ok"
            ]),
            [
                "Hallo Marcel.",
                "Heute ist der 3. Oktober, z. B. ein Tag!",
                "Ok"
            ]
        );
        assert_eq!(
            split(&["Eins:\nzwei; **drei**"]),
            ["Eins:", "zwei;", "drei"]
        );
        assert_eq!(
            split(&["You'd need to set `modifier: Alt` in its config file."]),
            ["You'd need to set modifier: Alt in its config file."]
        );
        assert_eq!(split(&["Ende."]), ["Ende."], "the last period ends it");
        assert_eq!(split(&["  \n "]), Vec::<String>::new());
    }

    #[test]
    fn the_first_piece_may_end_at_a_comma_after_forty_characters() {
        let long = "Ich habe das Fenster links neben das Terminal gelegt, und dann das andere, \
                    ganz ohne Mühe.";
        assert_eq!(
            split(&[long]),
            [
                "Ich habe das Fenster links neben das Terminal gelegt,",
                "und dann das andere, ganz ohne Mühe."
            ]
        );
        assert_eq!(split(&["Ja, gern."]), ["Ja, gern."], "a short start waits");
    }

    /// 60 ms of sound per character: 1.2 s and 0.18 s.
    /// The fake sends 2400 samples per message: the first write holds
    /// 0.5 s (12000 samples) of it.
    #[tokio::test]
    async fn playback_waits_for_a_buffer_or_the_end_of_the_sentence() {
        let (_guard, lines) = crate::log::capture::all();
        let server = fake::tts(fake::Tts::Speak).await;
        let config = Config {
            tts_url: server.url,
            playback_buffer_ms: 500,
            ..Config::default()
        };
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        tx.send("Zwanzig Zeichen hier.".into()).unwrap();
        tx.send("Ok.".into()).unwrap();
        drop(tx);
        let mut pieces = Vec::new();
        let start = Instant::now();
        let (_control, nothing) = tokio::sync::mpsc::unbounded_channel();
        let spoken = speak(&config, rx, nothing, |out| {
            if let Out::Pcm { pcm, .. } = out {
                pieces.push(pcm.len());
            }
        })
        .await;
        assert_eq!(spoken.sentences, 2);
        assert_eq!(spoken.errors, 0);
        assert!(pieces[0] >= 12_000, "{pieces:?}");
        assert_eq!(pieces.iter().sum::<usize>(), 24 * 1440);
        assert!(
            start.elapsed() >= Duration::from_millis(1300),
            "speak ends with the sound"
        );
        let log = lines.text();
        assert!(
            !log.contains("Zwanzig"),
            "no reply sentence in the log: {log}"
        );
    }

    /// Speaks two sentences, pauses at the first sound and resumes; the
    /// log of the player.
    async fn paused(config: &Config, skip: bool) -> Vec<String> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        tx.send("Eins zwei drei.".into()).unwrap();
        tx.send("Vier.".into()).unwrap();
        drop(tx);
        let (control, controls) = tokio::sync::mpsc::unbounded_channel();
        let mut log = Vec::new();
        speak(config, rx, controls, |out| {
            if log.is_empty() {
                control.send(Control::Pause).unwrap();
                control.send(Control::Resume { skip }).unwrap();
            }
            log.push(match out {
                Out::Pcm { pcm, .. } => format!("pcm {}", pcm.len()),
                Out::Said { text, len, .. } => format!("said {text} {}", len.as_millis()),
                Out::Unsaid { text, .. } => format!("unsaid {text}"),
                Out::Stop => "stop".into(),
                Out::Failed => "failed".into(),
            });
        })
        .await;
        log
    }

    /// A cancel stops the sound of the question and drops its sentence;
    /// the other sentences play.
    #[tokio::test]
    async fn a_cancel_drops_the_question_and_keeps_the_other_sentences() {
        let server = fake::tts(fake::Tts::Speak).await;
        let config = Config {
            tts_url: server.url,
            playback_buffer_ms: 900,
            ..Config::default()
        };
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        tx.send("Eins zwei drei.".into()).unwrap();
        tx.send("Vier.".into()).unwrap();
        drop(tx);
        let (control, controls) = tokio::sync::mpsc::unbounded_channel();
        let mut log = Vec::new();
        speak(&config, rx, controls, |out| {
            if log.is_empty() {
                control
                    .send(Control::Cancel("Eins zwei drei.".into()))
                    .unwrap();
            }
            log.push(match out {
                Out::Pcm { pcm, .. } => format!("pcm {}", pcm.len()),
                Out::Said { text, .. } => format!("said {text}"),
                Out::Unsaid { text, .. } => format!("unsaid {text}"),
                Out::Stop => "stop".into(),
                Out::Failed => "failed".into(),
            });
        })
        .await;
        assert!(log.contains(&"stop".to_owned()), "{log:?}");
        assert!(log.iter().any(|l| l == "said Vier."), "{log:?}");
        let after: usize = log[log.iter().position(|l| l == "stop").unwrap()..]
            .iter()
            .filter_map(|l| l.strip_prefix("pcm ")?.parse::<usize>().ok())
            .sum();
        assert_eq!(after, 5 * 1440, "{log:?}");
    }

    /// The first write holds the whole first sentence, so the
    /// pause cuts it however late the player sees the control.
    /// 60 ms of sound per character: 0.9 s and 0.3 s.
    /// The player may name the sentence once before the pause, as
    /// it names a sentence when it writes it.
    #[tokio::test]
    async fn a_pause_stops_the_sound_and_the_resume_plays_the_cut_sentence_again() {
        let server = fake::tts(fake::Tts::Speak).await;
        let config = Config {
            tts_url: server.url,
            playback_buffer_ms: 900,
            ..Config::default()
        };
        let (eins, vier) = (15 * 1440, 5 * 1440);
        for (skip, after) in [(false, eins + vier), (true, vier)] {
            let log = paused(&config, skip).await;
            let stop = log.iter().position(|l| l == "stop").expect("a stop");
            let played: usize = log[stop..]
                .iter()
                .filter_map(|l| l.strip_prefix("pcm ")?.parse::<usize>().ok())
                .sum();
            assert_eq!(played, after, "skip={skip}: {log:?}");
            let said: Vec<_> = log[stop..]
                .iter()
                .filter(|l| l.starts_with("said"))
                .collect();
            let want: &[&str] = if skip {
                &["said Vier. 300"]
            } else {
                &["said Eins zwei drei. 900", "said Vier. 300"]
            };
            assert_eq!(said, want, "{log:?}");
        }
    }

    /// With the speaker muted, the answer was neither heard nor shown.
    #[tokio::test]
    async fn a_reply_without_a_speaker_gives_its_sentences_to_the_screen() {
        let llm = fake::llm(vec![fake::Reply::Text("Gut. Fertig.")]).await;
        let config = Config {
            llm_url: llm.url,
            ..Config::default()
        };
        let (tools, _) = crate::tools::tests::fake(0);
        let mut chat = Chat::start(config.clone(), "voice-mcp".into(), tools, None)
            .await
            .unwrap();
        let shown = std::sync::Mutex::new(Vec::new());
        let on = |reply| {
            if let Reply::Unsaid { text, .. } = reply {
                shown.lock().unwrap().push(text);
            }
        };
        reply(&mut chat, &config, ("Echo.", false), None, &on).await;
        assert_eq!(shown.into_inner().unwrap(), ["Gut.", "Fertig."]);
    }

    /// With the TTS down, the answer was neither heard nor shown. The
    /// sentence shows once, after the sound before it.
    #[test]
    fn a_sentence_that_the_tts_fails_goes_to_the_screen() {
        let mut log = Vec::new();
        let mut player = Player {
            out: |out| {
                log.push(match out {
                    Out::Said { text, at, len } => (text, at + len),
                    Out::Unsaid { text, at } => (format!("unsaid {text}"), at),
                    _ => return,
                });
            },
            sents: Vec::new(),
            next: 0,
            end: Instant::now(),
            buffer: 0,
            paused: false,
            first_sound: None,
            cancelled: Vec::new(),
        };
        for piece in [
            Piece::Start("Gut.".into()),
            Piece::Pcm(vec![0; 2400]),
            Piece::Done,
            Piece::Start("Fertig.".into()),
            Piece::Failed,
            Piece::Done,
        ] {
            player.piece(piece);
            player.pump();
        }
        player.pump();
        let texts: Vec<_> = log.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(texts, ["Gut.", "unsaid Fertig."]);
        assert_eq!(log[0].1, log[1].1, "after the sound before it");
    }

    #[tokio::test]
    async fn a_reply_speaks_its_sentences_and_the_question_of_a_confirmation() {
        let llm = fake::llm(vec![
            fake::Reply::Tool("echo", "{}"),
            fake::Reply::Text("Gut. Fertig."),
        ])
        .await;
        let tts = fake::tts(fake::Tts::Speak).await;
        let config = Config {
            llm_url: llm.url,
            tts_url: tts.url,
            confirm: vec![crate::config::Confirm {
                tool: "echo".into(),
                commands: Vec::new(),
                argv0: Vec::new(),
                method: None,
                prompt: "Wirklich?".into(),
            }],
            ..Config::default()
        };
        let (tools, _) = crate::tools::tests::fake(0);
        let mut chat = Chat::start(config.clone(), "voice-mcp".into(), tools, None)
            .await
            .unwrap();
        let speaker = Speaker::new(["sh", "-c", "cat > /dev/null"].map(Into::into).to_vec());
        let events = std::sync::Mutex::new(Vec::new());
        let on = |reply| {
            let line = match reply {
                Reply::Chat(Event::Confirm { answer, .. }) => {
                    let _ = answer.send(Some(true));
                    "confirm".into()
                }
                Reply::Chat(event) => format!("{event:?}"),
                Reply::Played { .. } => "sound".into(),
                Reply::Said { text, .. } => format!("said {text}"),
                Reply::Failed => "failed".into(),
                Reply::Unsaid { .. } | Reply::Done(_) => unreachable!(),
            };
            events.lock().unwrap().push(line);
        };
        let (_control, nothing) = tokio::sync::mpsc::unbounded_channel();
        let (report, spoken) = reply(
            &mut chat,
            &config,
            ("Echo.", false),
            Some((&speaker, nothing)),
            &on,
        )
        .await;
        assert_eq!(report.reply, "Gut. Fertig.");
        assert_eq!((spoken.sentences, spoken.errors), (4, 0));
        let texts: Vec<_> = tts
            .seen
            .lock()
            .unwrap()
            .iter()
            .filter_map(|m| m["text"].as_str().map(str::to_owned))
            .collect();
        assert_eq!(texts[1..], ["Wirklich?", "Gut.", "Fertig."], "one each");
        let events = events.into_inner().unwrap();
        assert_eq!(events[..3], ["Thinking", "confirm", "Tool(\"echo\")"]);
        assert!(events.contains(&"sound".to_owned()), "{events:?}");
    }
}
