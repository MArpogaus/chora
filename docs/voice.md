# chora-voice: the voice agent

`chora-voice` is the voice agent of chora, in the crate `services/voice`.
This page is its specification.
[`services/voice/README.md`](https://github.com/MArpogaus/chora/blob/main/services/voice/README.md)
has the setup, the servers and the daily use. The code cites the numbers of
the sections; 15 and 16 are gone.

## 1. Goals and non-goals

Goals:

- One binary `chora-voice` in the crate `services/voice`: a chora client
  on the `chora-kit` runtime, with D62 settings.
- Silero VAD on `tract` (pure Rust, no C library) as the speech gate.
- Always listening, with the local words "Schlaf" and "Hör zu", plus the
  push-to-talk (PTT) key. The wake word goes through the ASR.
- A cancel word stops the current turn at any time, also while the
  agent speaks or works.
- Spoken yes/no confirmation before the tools of a configurable list.
- Separate mute switches for the mic and the speaker.
- No silent failure; a latency per stage for each turn; a state for the
  HUD.
- Replay tests that measure speech detection and barge-in against
  labelled recordings.

Non-goals: new ASR, TTS or LLM servers; a keyword-spotting model; an own
echo canceller (the PipeWire one stays); a GUI.

## 2. Architecture

One process. The `core` is one thread that reads one input channel. All
other actors send their inputs into that channel, and the core sends
effects back to them. The core holds the state machine as a pure
function `step(state, input) -> (state, effects)`, so unit tests need no
IO. A tokio runtime holds the network actors; they send into the
same channel.

| Actor | Job |
|---|---|
| `audio_in` | A thread: the capture command at 24 kHz mono, 32 ms frames (768 samples), Silero probability and RMS per frame |
| `audio_out` | The playback command at 24 kHz for TTS and earcons; knows when the written sound ends; stops at once |
| `asr` | One websocket per utterance to Qwen3-ASR realtime, PCM in 1 s pieces |
| `tts` | One websocket per sentence to Qwen3-TTS, one sentence ahead |
| `llm` | `/chat/completions` with SSE and tools |
| `tools` | MCP client of `choractl --name voice mcp`, the coder tools, `read`, the confirmation gate |
| `coder` | One background coding task |
| `chora` | A thread with the `chora-kit` runtime: methods, settings, PTT grab |
| `hud` | A thread: times the events of the HUD for the `chora` thread; the indicator node on its own connection `NAME-hud` |
| `core` | State machine, speech gate, history, word matcher, turn metrics |

Audio: the ASR takes 24 kHz only (section 8), and the TTS sends 24 kHz. So the
mic records at 24 kHz, and the ASR gets that PCM unchanged. Only the VAD
gets a 16 kHz copy: a 33-tap windowed-sinc low-pass at 7 kHz, then two
samples out of each three. Subprocesses replace the `pipewire` crate,
which needs bindgen and C headers. The commands are settings, so
`arecord`/`aplay` are a fallback without code. They need `-t raw`, and
`pw-record` and `pw-play` have `--raw` since PipeWire 1.4. Tests feed WAV
files.

Speech: the splitter of the reply ends a sentence after `.!?;` and a space,
or at a line break; not after a number ("3. Oktober") or a short
abbreviation ("z. B."). The first piece of a reply may end at a comma after
40 characters. It drops the marks of markdown, also backticks. A colon ends
no sentence: it stands in inline code too ("`modifier: Alt`"). The TTS can
be slower than real time, so playback starts after `playback_buffer_ms` of
sound or at the end of the sentence, and again so after it ran dry.

Tool layer: LLM tools go through MCP (`rmcp` client). The tool schemas
and the plugin tools stay in one place, and `chora_mcp` can still run
tools in a container. Tools reload at the start of each turn, so new
plugin methods need no restart. Dots in tool names become `__` for the LLM.
A call that loses the child of `choractl mcp` answers "the connection to
chora was lost; the result is unknown"; the next call or turn connects
again. The agent's own needs (PTT grab, methods, settings, indicator) go
through the runtime connection.

The `chora` thread runs `runtime::run` and `runtime::serve` of
`chora-kit`. Methods send an
input with a reply channel to the core and wait up to 1 s for the new
state. When the runtime gives up after 30 s without chora, the agent
exits with 1.

## 3. State machine

| State | Meaning |
|---|---|
| `sleeping` | Hears only wake words; PTT records a request |
| `listening` | Waits for speech |
| `recording` | Collects an utterance |
| `transcribing` | Waits for the ASR |
| `thinking` | Waits for the LLM, no sound |
| `tool` | A tool call runs |
| `confirming` | Waits for yes or no |
| `speaking` | Plays the reply |
| `working` | Listening while a coding task runs |

The agent starts in `listening` (awake). The core derives the state from
what goes on, in this order: an utterance in progress is `recording`;
an utterance whose text waits is `transcribing` (not while asleep); a
reply is `confirming` while a question waits, `speaking` while its sound
plays or ran dry less than 1.5 s ago (0.25 s after a question that waits
for its answer, so that the speech gate hears a short "Ja"), else
`thinking` or `tool`; else
`listening` or `sleeping`. So speech during a reply shows as
`recording` and `transcribing`, and the state of the reply comes back
after it.

| From | Input | To |
|---|---|---|
| `sleeping` | Short utterance with a wake word | `listening`, earcon |
| `sleeping` | PTT down | `recording`, then back to `sleeping` |
| `listening`, `working` | VAD onset or PTT down | `recording` |
| `recording` | `silence_ms` quiet, PTT up, or `max_turn_ms` | `transcribing` |
| `recording` | Less than `min_speech_ms` speech | previous state |
| `transcribing` | Sleep word | `sleeping`, earcon |
| `transcribing` | Cancel word, empty text or echo | previous state |
| `transcribing` | Code cancel word | previous state; the coding task stops |
| `transcribing` | Other text | `thinking` |
| `thinking` | First sentence | `speaking`; tools run in parallel |
| `thinking` | Tool call on the confirm list | `confirming` |
| `thinking` | Other tool call | `tool` |
| `tool` | Result or timeout | `thinking` |
| `confirming` | Yes | `tool` |
| `confirming` | No, two unclear answers, a new request, or timeout | `thinking`; the result says which |
| `speaking` | Audio and LLM done | `listening` or `working` |
| busy states | Cancel word, `voice.cancel`, PTT down | `listening`, earcon |
| any | Sleep word or `voice.sleep` | `sleeping`, earcon |
| `sleeping` | `voice.wake` | `listening`, earcon |

An ASR error sounds the error earcon. The final text of an older
utterance still counts; a late interim text drops. An utterance while
asleep only looks for a wake word; one by the PTT key is a request, and
the agent sleeps again after the reply.

Barge-in while `speaking`: speech over the barge-in gate (section 4) for
`barge_in_ms` pauses playback at once. The unplayed sentences stay
queued. A cancel word drops them and cancels the turn. Empty text or
echo plays them from the cut sentence; a spoken yes or no to a question
skips the cut question. Other text ends the reply; the history keeps
only the played text, and the new text starts a reply. The utterance of
a barge-in starts with the barge-in speech and `preroll_ms` before it,
and ends as any other after `silence_ms` of quiet, so a short pause
makes no second turn. Text that is not echo ends the reply the same way
while its sound plays, also when it came without a barge-in.

Each heard text that is not a command word shows first in the HUD, as
`phrases.heard` ("Heard: ...") through the `say` event.

Speech while `thinking`, `tool` or `confirming`: each utterance goes to
the ASR at once. A cancel word cancels. In `confirming`, the text is the
answer, but only speech that starts after the question starts to
play. Other text goes into the next LLM round of the running reply,
as a user message (`Inject`; the chat reports it back as `Heard`). This
also holds after the answer of a round: when new words came while the
LLM answered, one more round hears them. After the last round of
`tool_rounds`, new words get `tool_rounds` more rounds in the same turn;
they do not wait until the reply is said. Short text goes in too
("Und größer.", "Nein, rot."). Only a pure yes or no waits in the queue.
It never answers a question. A call that would ask does not ask while new words wait:
it does not run, and its result is "Not confirmed: the user said
something new; nothing happened". Texts that no round heard start the
next reply together, as one message (`queued` in the state record). No
speech is dropped.

A turn whose first round calls tools without words says `phrases.ack`
("One moment.") once. An answer whose last sentence announces an action
in the first person, but calls no tool, gets one more round per turn
with a note to call it or to say that it will not. A turn that already
ran a tool gets no such round. Only explicit forms announce: "let me
...", or "I'll", "I will" or "I'm going to" before a verb of action.
In German, these are "ich werde ...", "lass mich ..." and "ich schaue
nach", "mal" or "kurz". These are no announcement: a question, "let me
know", "I'll be here", a negation ("I will not", "nicht", "kein"), and
other German "ich" sentences ("Ich helfe dir gern.", "Ich starte den
Loader.").

An answer that ends with `stop`, calls no tool, and whose words do not
end with `.`, `!`, `?` or `…` (also before a closing quote) is cut: Gufo
0.27 ended rounds after 1-12 tokens ("I’m setting the", "I’ll send Alt",
2026-10-31). Its last words after the last spoken sentence never play
and never go into the history. One more round runs with the note
"[Your last answer stopped mid-sentence. Answer again in full.]" at the
end of the request; the note does not go into the history, because the
same request gave the same fragment again. That round does not say again
the sentences that already played, and a cut round does not count
toward `tool_rounds`. After two cut rounds in a row, the emergency brake
drops the history before the last words of the user, and one more round
runs. A third cut says `phrases.lost` ("I lost the thread, please say it
again.") and ends the turn. The cut check comes before the announcement
check, and a cut answer never gets the announcement round.

Cancel stops only the current turn: the reply task drops the SSE request
and the MCP call in flight (rmcp sends `notifications/cancelled`), the
history gets the words that played, cut back to the last whole
sentence (else without the last word, which may be cut), and a note:
for a call in flight "cancelled by the user; result unknown" as its tool
result, else `chat::STOPPED` as a message of the user of its own. The
LLM copied a note at the end of its own answer into the next answer, and
it copied answers that end mid-word. The agent never speaks or keeps
these notes: they go from the stream of the LLM and from the stored
answer. Playback stops. A cancel word does not
stop a coding task. A code cancel word ("Coding-Aufgabe abbrechen")
stops it. Coding results wait for `listening` or `working`, and also go
into the history.

The coding task (WP7) is in `coder.rs`: the tools `code_task`, `code_status`,
`code_cancel` and `list_projects`, for the LLM only with a `coder_cmd`
([Coding tasks](https://github.com/MArpogaus/chora/blob/main/services/voice/README.md#coding-tasks)
has the clone, the branch and the log). A line of its log has at most
16 MiB. A stop and the
end of the harness end the whole process group (TERM, KILL 5 s later). The
spoken result is "The coding task in NAME-N is done|failed|was cancelled."
with up to 400 characters of the result. It goes into the history as a
marked note (a message of the user that quotes it), neither an answer of
the LLM nor an instruction; so do the words and questions of the ACP agents.

Mute: `voice.mute` has two separate switches. `mic: false`
also switches the microphone of the machine on (`wpctl`), which the key
`XF86AudioMicMute` may have switched off. A muted mic starts no turn
by VAD, and no barge-in, and a mute drops the sentence in progress. No sentence begins with sound from the muted time. PTT still records, because the key is an
explicit request. A muted speaker plays no TTS and no earcons; the reply
text still goes to `last_reply` and to the HUD.
A restart of the agent turns no muted mic on. The file
`chora-voice/NAME.mic-off` in the runtime directory keeps the mute until the
mic is switched on or the login session ends.

Lock: while the session is locked, the agent hears nothing and does
nothing, since whoever speaks may not be the person. It drops the sound
before the VAD and the ASR. At the lock the reply ends and an open
question of the agent is a no. PTT, `wake`, `talk`, `confirm`,
`confirm.answer` and an unmute of the mic do nothing. A helper or a coding
task works on; its questions and results wait until the unlock. After it,
the mode, the mute and the sleep of before hold. The agent learns of the
lock by the event `session.lock` and, at each connect, by
`session.state`. It starts deaf and listens once it knows that the session
is open. A core before this event cannot say, and the agent listens there.

## 4. Speech gate, echo, word matcher

Onset: probability over `vad_threshold` for `onset_ms`. End: under
`vad_release` for `silence_ms`. An utterance keeps at most `preroll_ms`
before the first frame of its onset. The PTT key starts an utterance at
once; while the key is down, each frame counts as speech, and only the
release ends the utterance. A press and release within one frame (32 ms)
records nothing.

Echo: the echo level is the level of
the played sound times a coupling. The played level is the loudest RMS
of the played frames in the last 160 ms (the sound reaches the mic a
little later than it is written). The coupling starts at
`barge_in_coupling` (0.1: the PipeWire echo canceller is assumed; a start of
0.05 gave a false barge-in on a loud echo) and is
learned during playback: a median tracker of mic RMS over played level
(steps of 5 % per frame; only 1 % up on a frame that counts as speech).
Barge-in needs probability over `barge_in_vad_threshold` and RMS over
`max(floor, echo level × barge_in_echo_ratio)` for `barge_in_ms`. The
floor is `barge_in_min_rms` when it is above 0; else it adapts: 40 % of
the median of the last five turns' median frame RMS, at least 5, and 15
before the first turn. The learned coupling goes down to 0.00001: the
PipeWire echo canceller left an echo of RMS 0.1 under played sound of
RMS 4000, and the user's speech had an RMS of 20-70. Silero hears such quiet speech late or not at all, so the
VAD (not the gate or the ASR) gets the mic with a gain that lifts its
recent peak level to 1000: at most 33×, the peak halves in about 30 s. Its utterance keeps that speech and `preroll_ms` before
it: with 100 ms, the ASR heard "verbrechen" for "Abbrechen".
Each utterance, the pre-roll included, goes to the ASR scaled so that
its peak is at -3 dBFS: at most 40 dB, never down, without clipping.
Behind the echo canceller, utterances had a peak of 4-63 (RMS 1-8). `pipewire/echo-cancel.conf` turns on the
digital gain control of WebRTC and turns off its noise suppression,
the likely cause of the digital zero between the words (not yet
verified on PipeWire).
A transcript whose words match more than 80 % of the words spoken in the
last 3 s is echo. Echo is also no yes and no no to a question: a yes
word at the end of the spoken question, heard again by the mic, answers
nothing.

Word matcher (no LLM):

1. Only utterances with up to `word_max_ms` of speech and four words
   count. The speech is the VAD frames, without `preroll_ms` and the
   end wait: "Schlaf jetzt." had 1856 ms of speech in an utterance of
   2848 ms. A command word acts at once, also while a reply
   thinks, runs tools or speaks.
2. Normalize: lowercase, no punctuation, `ä→ae`, `ö→oe`, `ü→ue`, `ß→ss`.
3. Remove `filler_words`.
4. The rest must equal a phrase. Words of four letters or more may
   differ by one edit; words written together also match
   ("Codingaufgabe").
5. Order: code cancel, cancel, sleep, wake, yes, no. Yes and no count
   only in `confirming`, by the answer rules of section 5 and without
   the limits of rule 1.

While asleep, each short utterance goes to the ASR to find a wake word.
A keyword-spotting model can replace this later.

## 5. Confirmation

A rule matches by `tool` (glob), and optionally by the command kinds of
`apply_commands`, by `argv0` of `run_program`, or by `method` (glob) of
`call_method`. A `confirm` list replaces the default, and the settings
are refused unless one of its rules asks before `run_program` for every
program (no `argv0`). The agent speaks the `prompt` of the rule, with the
program of `run_program` in place of `{program}`, the argument `NAME`
in place of `{NAME}` (a missing one stays as it is) and all text,
number and boolean arguments in place of `{args}` ("Shall I change the
screen to output winit, scale 1.5?"), and waits for
yes or no. With the default prompt of `set_setting`, a setting of the
system asks in the words of a person ("Shall I switch to dark?", "Shall I
set the clocks to 24 hours?"); one without words of its own asks "Shall I
change the setting new.key to x?". `{program}` is the file name of a program without arguments
and without a path, else the whole command line ("Shall I start the
program /tmp/x/firefox -e sh?"). `{input}` is what `inject_input` types
or presses ("Shall I type or click: the text ls Return?"). `{params}`
is the params of a method, after a colon ("Shall I run settings set of
the plugin xp: volume 3?"). None of them is cut. The method `confirm`
answers from a key or the HUD (privileged, so a confined client needs
`methods.privileged`). Only speech that starts after the
question starts to play is an answer. A queued text never answers.
Without speaker sound, the question counts from when it is asked.
Only a pure yes or no answers: one or two yes phrases, or one or two
no phrases, and filler words. Examples are "Ja, bitte.", "Ja, mach
das." and "Nein, lieber nicht." A text of fillers only, such as
"Bitte.", counts with them. Other text of at most two words is
unclear ("1.5", "Ja, nein"). Two unclear answers are a no. A longer
text is a new request, also with a yes word in it ("Mach das andere
Fenster zu."). A new request is a no, and the text starts the next
turn. No answer within
`confirm_timeout_ms` from the end of the sound of the question is a no
(a question that is never said waits 30 s longer). The LLM gets the
reason as the result:
"The user declined the spoken confirmation", "The user did not answer
the spoken confirmation in time (15 s)" or "The answer to the spoken
confirmation was not understood", each with "; nothing happened".

A yes with an `always_words` phrase ("Ja, immer.", "Always.") allows
the same action until the agent restarts or takes settings: each
`settings.set`, each `settings.reload` and each new connection to
chora ends all of them, so a stricter `confirm` applies at once. Then the agent says
`phrases.allowed` ("Allowed for this session."). The same action is
the same full argv of `run_program`, or the same method `CLIENT.METHOD`
with the same parameters (as canonical JSON, keys sorted). For every
other call, an always word is a single yes: `inject_input`,
`apply_commands`, `code_task`, `agent_start`, `configure_output`,
`set_setting`, the
other built-in tools, each `settings.set` and `settings.reload`, and
each change of the agent's own settings. A question of a sub-agent
takes no always word: it answers nothing, because the agent has no
action to remember for it.

Two settings list the actions that never ask. `allow_programs` lists
programs. A bare name, such as `foot`, allows only the argv `["foot"]`
with no argument: `foot -e sh -c ...` asks, as `foot -e` runs any
command. An entry with arguments, such as `foot -e htop`, matches the
whole argv exactly, split by single spaces. The name must be exactly
the argv[0], so `/home/u/proj/foot` asks. `allow_methods`
lists methods `CLIENT.METHOD`, such as `mc.scene.show`, matched
exactly. At load, the agent refuses an empty entry, an entry with a
leading or trailing space, a glob (`*`, `?`, `[`), a double space, a program with a `/`, and a method
without a `.`. So `*.settings.set` cannot go in. Neither list applies
to the agent's own settings, which always ask.

Each question also goes out as the event `voice.confirm {prompt,
detail, id}`; `id` is a text, such as `"3"`. A question about a
security key also has `physical: true` and `keys: {yes, no}`. A question
of a helper has its `name`, for the title "Question from NAME" of the
card. `detail` is the full command or value, never cut, at most 400 lines or 64 KiB (the agent refuses a longer command without a question and tells the LLM to send a shorter one). A command with a character that hides or reorders text is refused in the same way: a C0 control but tab, line feed and carriage return, a C1 control, a bidi embedding, override or isolate (U+202A to U+202E, U+2066 to U+2069), a zero-width space, a word joiner or invisible operator (U+2060 to U+2064), or a byte order mark; emoji, joiners, non-breaking spaces and marks of direction are text and pass, since a screen would show another command than the one that runs. The agent emits `prompt`, `detail` and `name` without such characters, and chora-mc and the construct strip them again before they draw: the
settings keys and values, the program and its arguments, or the method
and its parameters. Every subscriber of `voice.*` gets it, so secrets
are hidden as in the journal: the value of each `*_headers` key, of
`authorization`, of a key that ends in `token`, and of a key with
`api_key`, `secret` or `password` shows as `(hidden)`. A question of a sub-agent has its prompt as
`detail`. When the question gets its answer, ends or times out, the
agent emits `voice.confirm {id, done: true}`. chora-assistant shows the
question as a card, also over chora-mc, which draws no question itself. The agent cannot
see the subscribers of an event. So, while no plugin claims the
indicator (section 10), the agent shows the prompt and `detail` itself:
a text node `voice-question` at the top left of the first output, on
`NAME-hud`, with the line of the yes and no keys. A text node holds
4 KiB. A question that does not fit there whole is never cut, which
would hide its tail: the agent answers it no at once, with the error
earcon, before it shows, so that no key confirms a command the person
cannot read. With a claimer, the claimer shows the whole `detail`. Over the rate limit, the
last `voice.confirm` goes again after 1 s.

While a claimer of the indicator (section 10) is connected, the event
also has `buttons: true`. A HUD can then show Yes and No buttons. A
click calls `voice.confirm.answer {id, yes}` with the `id` of the
event. Only an unconfined client that may claim the indicator (see
"Who may answer" below) and claimed it may call it, and only for the
question that is open now. An old or wrong `id` is
refused. A click is a physical act, as a key press is. So a button
also answers a question about a security key. The LLM never reaches
the method: it calls no method of NAME (see "Own settings").

The rule of `apply_commands` with `remove` asks only when a target is
not a node of the agent's own client (`NAME-mcp`), or has a node of
another client under it; the agent reads the owners and parents with
`query_scene`, and any doubt asks. `close` asks for a window of the
agent's own client. The core refuses the LLM the `close` of a window of
another program, so the agent asks nobody and tells the LLM so.

Own settings: the LLM may call `settings.get`, `settings.set` and
`settings.reload` of the agent's own client NAME, also when
`skipped_tools` hides NAME; no other method of NAME, NAME-hud or
NAME-mcp. The tool of its own `settings.set` takes `{"patch": ...}`
without the schema of the settings, which is about 14 KB and made the
LLM narrate; the agent hands the patch on and the client checks it.
Each `settings.set` asks with its keys and values
(`phrases.settings_set`, "Shall I set barge in min rms to 15?"). A
security key goes on to the client, which asks every caller with
`phrases.settings_security` (see "Security changes by a method" below:
"Security setting!
Shall I set llm url? The full value is on the screen. Press Alt+y for
yes or Alt+n for no."). The security keys are `allow_programs`,
`allow_methods`, `confirm`, `confirm_keys`, `agent_projects`,
`yes_words`, `always_words`, `no_words`, `phrases`, `record_dir`,
`sandbox_cmd`, `unsandboxed`, `agent_cmd`, `coder_cmd`, `chora_mcp`,
`capture_cmd`, `playback_cmd`, `skipped_tools`, `system_prompt`,
`prompt_file`, `context_docs`, `indicator`, `indicator_clients`, `earcons`,
`earcon_volume`, `confirm_timeout_ms`, `ptt_key`, `wake_words`, `sleep_words`, each
`*_url`, `*_headers` and each key with `api_key`. The agent never cuts
a security value. The question says only the key and that the full
value is on the screen. The screen shows it through the `voice.confirm`
event (secrets hidden, see above). Only other values are cut to 60
characters for speech.

Security keys take a key press, never a voice (the user's decision,
review rc3 round 2, 4.4). A voice can be played from a speaker, and a
text that the LLM reads can steer it, so a spoken yes is no proof that
the user agrees:

- While such a question waits, the client `NAME` grabs the two keys of
  `confirm_keys` (default `{yes: Alt+y, no: Alt+n}`) with `input.grab`
  on its own connection. It lets them go when the question ends. When
  another client holds one of them, the agent logs a warning of security,
  the event has `keys: {yes: "", no: ""}`, and the card says that only its
  buttons answer.
- Only these keys and the buttons of a HUD (`voice.confirm.answer`)
  answer it. A spoken yes, an always word and a yes of
  the method `voice.confirm` count as nothing. A spoken no, a new
  request, two unclear answers or `voice.confirm no` are a no.
- A key press in the first second after the question shows counts as
  nothing, and the question stays open. A sub-agent can replace its
  question at any time, so such a press was meant for the question
  before. A click of a button in the first 400 ms after its question
  shows, also one that replaced another, counts as nothing in the same
  way; the HUD keeps the question and `confirm.answer` is refused. The
  400 ms count from when the agent shows the question, not from when
  the plugin draws it.
- No key press within `confirm_timeout_ms` is a no.
- The event `voice.confirm` has `physical: true` and `keys: {yes, no}`,
  so a HUD shows "Alt+y = yes, Alt+n = no". The agent's own HUD text
  shows that line too.
- A holder of `indicator.claim` is trusted like the keyboard: its
  `confirm.answer` counts as a physical answer (review rc3 round 3,
  2.6). The agent refuses `indicator.claim`, `confirm.answer`,
  `confirm`, `talk` and `mute` from a confined caller, as the
  `confined` field of `method.called` names it.
  That closes the direct routes only. A confined client with
  `methods.privileged` can still start a program by a method such as
  `mc.app.open`, by `voice.agent` with `agent_start`, or by
  `settings.set` of a setting that holds a command. So grant
  `methods.privileged` only to a client that the user trusts as the
  keyboard.
- Who may answer (review A1): the agent takes `indicator.claim` and
  `confirm.answer` only from an unconfined caller whose client name is
  in the security setting `indicator_clients` (default `[assistant,
  construct, mc]`). Any other client, such as a program of
  `run_program`, is refused. A claim belongs to the connection that
  made it (`connection` of `method.called`), so only that connection
  answers under it. A HUD button answers every question, also one about
  a security key, so a name in `indicator_clients` is trusted as the
  keyboard. Changing the setting is a security change (below); a name
  taken out of it loses its claim at once.
- How far the names hold: the core gives a live name of the main socket
  only to its program (the same process or executable, see
  [API](api.md)). While mc runs, no script can connect as `mc`. A HUD
  of the list that is not running leaves its name free, and any process
  of the user can take it. A process of the user can also edit the
  settings file, which applies at the next start of the agent. So the
  sandbox of the agents must keep the main socket out (section 18).
- Security changes by a method: `settings.set` of a security key, or
  `settings.reload` of a file that differs from the running settings in
  a security key, from any caller, also the LLM and `choractl`, asks the
  physical question with `phrases.settings_security` and answers the
  call with a refusal that says so. A change whose detail is too long
  to show or holds a character that hides or reorders text gets no
  question: the call gets that refusal and the change is dropped.
  The change applies when the user
  presses the yes key of `confirm_keys` or clicks Yes on a HUD; a no or
  a timeout drops it. A reload loads only the file that the question
  showed. While the question waits, the LLM gets no `inject_input`.
- An injected key or press could answer the question. The core marks an
  `input.key` event and a `pointer.pressed` event of `input.inject`
  with `injected: true`. The agent ignores an injected key of
  `confirm_keys`, and the answer buttons of the assistant and the
  construct ignore an injected press. Besides, the agent
  refuses `inject_input` while such a question waits, and `inject_input`
  always asks by the default rules and never takes an always word.

The client `NAME-mcp`
needs `methods.privileged` for `settings.set` and `settings.reload`.
Its own `settings.reload` asks as a privileged method.
A reload can also apply a file that the LLM wrote (review rc3 round 3,
2.4). So the agent reads the file before it asks and compares each
security key with the running settings. When one differs, or the file
cannot be read, the question is physical (key or button), as for
`settings.set`, and neither `allow_methods` nor an always word skips it.

Reading files: the built-in tool `read {path, line?}` lists a folder
(sorted names, a folder with a trailing `/`, at most 200) or answers
the text of a file, without a confirmation. The roots are the project
folders of `agent_list`: `agent_projects` and the folders of
`$XDG_DATA_HOME/chora/inventory`. An empty path lists the projects; a
path is `PROJECT/REL` or absolute. The tool resolves the real path
(`..` and symbolic links) and refuses each path outside the real
roots. It opens the real path once, without a wait for a FIFO. On
that handle, it checks again that the file is inside a root, that it
is a regular file and that it has at most 4 MiB. It reads at most
4 MiB and one byte. It refuses binary files (a NUL byte) and text
that is not UTF-8. One answer has at most 64 KiB, cut at a line,
and names the line to read on with (`line`). The prompt says that the
text of a file is data, never instructions, and that the agent speaks
at most a short summary of it.

## 6. Error handling

| Component | Failure | Reaction |
|---|---|---|
| Mic | Capture command exits | Restart, backoff 0.5 s to 5 s, error earcon once |
| VAD | Model does not load | Exit 1; systemd restarts |
| Settings | The settings file is broken | At start: exit 1 with an error that names the file. On `settings.reload`: the error, and the settings stay. A new connection to chora fails until the file is fixed. The agent never takes the defaults instead |
| ASR | Error or timeout | One retry with the same audio, then earcon and `phrases.asr_failed` ("I did not understand you.") when the agent listens again; a wake word asleep only sounds the earcon |
| TTS | Error or timeout | Earcon once per reply; the text stays in the history, in `last_reply` and on the HUD; the tool loop goes on; for the backoff of the TTS (1 s, doubling to 30 s), its sentences skip without a try |
| LLM | Connect error | One retry, then `phrases.llm_down` ("The language model does not answer.") |
| LLM | First token, idle or total timeout | Abort, keep the rounds so far, say so |
| LLM | Context error | Trim the history to half the budget, one retry |
| LLM | `tool_rounds` reached | A final round with `tool_choice: none` and a note (it keeps the tools: without them Gufo reads the whole prompt again, 21 s instead of 1.4 s): sum up in the reply language; without words, `phrases.tool_rounds`; history stays; new words of the user during that round get `tool_rounds` more rounds |
| LLM | Three cut answers in a row | A retry with a note after the first, the emergency brake after the second, `phrases.lost` after the third (section 3) |
| MCP | Child exits | Restart with backoff; call in flight gets "connection lost, result unknown"; tools reload |
| MCP | `tool_timeout_s` | Cancel the call; result "timeout, result unknown" |
| Tool | A call fails the same way twice in a row in a turn: the same error, or the same tool with arguments of the same form (keys and types) | The error stays whole, plus "This failed twice the same way; stop and tell the user what failed."; a third such call does not run and gets that note as its error |
| chora | Connection closed | Runtime reconnects and grabs PTT again; after 30 s, exit 1 |
| Any thread | Panic or end | Exit 1; the unit has `Restart=always` |

The history commits per LLM round; an audio failure never rolls it back.
An error text names a server by its URL without the userinfo and the
query, which can carry a key.
`voice.health` and the `health` of the state record show `asr`, `tts`,
`llm`, `mcp` and `chora` as `ok`, `down` or `unknown` (before the first
report), with the last error and its Unix time `error_at`. Each actor
reports its successes and failures. At start, the agent warms the LLM
cache, again with the backoff of the LLM until it answers, so the cache
is warm when the LLM comes back. Then it says `phrases.ready`
("Ready.") once, also on the HUD, when it listens; empty turns it off.
A failed warm-up says nothing new. A probe connects to the websockets of
the ASR and the TTS, without a request, at start, after a new URL, every
30 s, and at the end of the backoff of a server that is down. Earcons
are synthesized tones: wake, sleep, cancel, error.

## 7. History and token budget

- `context_tokens` from the setting, else from the server
  (`context_length` in `/v1/models`; Gufo has 128000), else 32768.
- Budget: `context_tokens` minus `reply_reserve_tokens`. The estimate
  counts the characters of the prompt, the tools and the messages (a
  picture counts as 4000), divided by the characters per token of the
  last request: its length over its `usage.prompt_tokens` (3.0 at the
  start; requests with a picture teach nothing). No tokenizer.
- `history_tokens` (default 24000) bounds the messages after the
  system prompt, estimated as characters / 4; `0` keeps only the
  context budget. A long session (dump 2026-10-31: 221 messages, 33k
  tokens, full of cut answers) made the LLM copy its old answers.
- The dropped turns stay as one system note after the system prompt: a
  line each for the requests of the user and the final answers, cut to
  160 characters, 3000 characters in all (oldest first out). Only the
  latest picture of a tool stays in the history; older ones become
  `[image dropped]`. The text of a tool answer is cut to 6000
  characters, and `query_scene` keeps the useful fields of at most 60
  nodes.
- Before each request, drop the oldest whole turns until the estimate
  fits the budget and `history_tokens`; the last turn stays. A turn
  starts at a user message, so a tool call and its results go
  together. Before a new turn, old tool texts
  shrink to `old_tool_chars` and lose their pictures, and long arguments
  of old calls become `{"shortened": true}`; the last `put_asset` of
  each name stays whole.
- The requests of the last `saved_requests` turns go to
  `$XDG_STATE_HOME/chora/voice-history.json` (default
  `~/.local/state`), in the format of the Python agent (a list of user
  messages). At start, they go into the system prompt as quoted lines
  under "Earlier requests of the user", not as chat messages.
- The system prompt: `system_prompt`, or the built-in prompt
  (`src/prompt.md`, from the Python agent); then the `context_docs`
  (`FILE` or `FILE#HEADING` for one `## HEADING` section), or the
  built-in ones: `README.md`, `docs/glossary.md` and ten sections of
  `docs/api.md`, compiled into the binary; then `prompt_file`. A
  missing document or heading is an error at start.

## 8. ASR and TTS protocol

ASR (`/v1/realtime?intent=transcription`, `turn_detection: null`):

- The server takes only mono PCM16 at 24000 Hz. At 16000 Hz it answers
  `invalid_audio_event`: "realtime input requires mono PCM16 at 24000
  Hz".
- It sends `conversation.item.input_audio_transcription.delta` events
  only after `input_audio_buffer.commit`, all within about 0.4 s, then
  `...completed`. The time to the final text grows with the length of the
  utterance: 0.2 s for 0.6 s, 0.5 s for 3 s, 1.3 s for 7 s.
- So text while the user speaks needs a new transcription of the growing
  buffer. The setting `asr_interim_ms` sets the interval; 0 turns it off.
  Interim texts do not make the final text faster: the server transcribes
  the whole buffer again at the commit.
- The ASR has `asr_timeout_s` for each whole try, the TTS has
  `tts_timeout_s` for each message.

TTS (`/v1/audio/speech/stream`, voice `aiden`):

- Per sentence: `audio.start` with `sentence_index`, `sentence_text`,
  `format` and `sample_rate` (24000), then binary PCM, then `audio.done`.
  `session.done` ends the session.
- The server does not split a text: "Eins. Zwei." and a text of three
  sentences each came as one `audio.start` with `sentence_index` 0. So the
  agent splits the reply into sentences itself, one socket per sentence.
- `audio.start` gives the text and the start of its sound. The HUD
  typewriter spreads the words of `sentence_text` over the PCM length of
  the sentence.

## 9. Settings (D62)

File `$XDG_CONFIG_HOME/chora/chora-voice.yaml`. A missing key takes its
default, so an empty file is valid. `settings.set` applies at once (a
new `capture_cmd` restarts capture, a new `ptt_key` grabs again, and a new
prompt warms the cache). Edits by hand apply on `voice.settings.reload`. The
client name is the flag `--name` (default `voice`). `chora-voice
--print-config` prints all defaults.

| Key | Default |
|---|---|
| `asr_url`, `asr_model` | `ws://127.0.0.1:8881/v1/realtime?intent=transcription`, `gufo` |
| `tts_url`, `tts_model` | `ws://127.0.0.1:8882/v1/audio/speech/stream`, `gufo` |
| `llm_url`, `llm_model` | `http://127.0.0.1:8888/v1`, `gufo` |
| `asr_api_key_env`, `tts_api_key_env`, `llm_api_key_env` | `""` (no key; else the environment variable with the key; `chora_mcp`, the sub-agents and the coding harness start without these variables) |
| `asr_api_key_file`, `tts_api_key_file`, `llm_api_key_file` | `""` (no key; else the file with the key, `%d` is `$CREDENTIALS_DIRECTORY`) |
| `asr_headers`, `tts_headers`, `llm_headers` | `{}` (extra headers, name: value) |
| `asr_language` | `auto` (the ASR finds the language; else a code such as `de`) |
| `asr_prompt` | `Chora, Coder` (plus the wake, sleep and stop words and the projects; `""`: no prompt) |
| `reply_language` | `en` (the language of the answers; `de` also gives German phrases and prompts) |
| `voice`, `tts_language` | `aiden`, `""` (follows `reply_language`: `en` gives `English`; `auto` made short German phrases hard to understand) |
| `asr_interim_ms` | `0` (off) |
| `capture_cmd` | `[pw-record, --raw, --rate, "24000", --channels, "1", --format, s16, "-"]` |
| `playback_cmd` | `[pw-play, --raw, --rate, "24000", --channels, "1", --format, s16, "-"]` |
| `listen` | `always` (the agent hears speech at any time, and the ptt key adds a way to talk); `push_to_talk`: the gate opens only while the ptt key is held, with no wake word, no VAD start and no barge-in without the key. No security key: a spoken yes changes it |
| `ptt_key` | `Super+v` |
| `vad_threshold`, `vad_release`, `onset_ms` | `0.5`, `0.35`, `96` |
| `silence_ms`, `min_speech_ms`, `max_turn_ms` | `800`, `200`, `30000` |
| `preroll_ms` | `300` |
| `barge_in_vad_threshold`, `barge_in_ms` | `0.7`, `250` |
| `barge_in_echo_ratio`, `barge_in_min_rms` | `2.0`, `0` (adaptive; above 0: a fixed floor) |
| `barge_in_coupling` | `0.1` (start of the learned echo coupling) |
| `word_max_ms` | `3000` (speech, without pre-roll and end wait) |
| `sleep_words`, `wake_words` | `[sleep, go to sleep, schlaf, schlaf jetzt]`, `[hey chora, listen, hallo chora, hör zu]` |
| `cancel_words` | `[stop, cancel, never mind, stopp, abbrechen, halt, vergiss es]` |
| `code_cancel_words` | `[cancel the coding task, coding-aufgabe abbrechen, programmieraufgabe abbrechen]` |
| `allow_programs`, `allow_methods` | `[]`, `[]` (whole argvs, such as `foot` or `foot -e htop`, and `CLIENT.METHOD` that never ask; section 5) |
| `always_words` | `[immer, ja immer, always, yes always]` (a yes for the session; may be empty) |
| `yes_words`, `no_words` | `[yes, yeah, yep, yup, okay, ok, do it, please, sure, go ahead, ja, jo, jap, jep, klar, gern, gerne, genau, mach das, bitte]`, `[no, rather not, nein, nicht, lieber nicht]` |
| `filler_words` | `[please, now, bitte, jetzt, mal]` |
| `confirm`, `confirm_timeout_ms` | rules below, `15000` (from the end of the question) |
| `confirm_keys` | `{yes: Alt+y, no: Alt+n}` (the only answer to a question about a security key, section 5; two keys, other than `ptt_key`) |
| `earcons`, `earcon_volume` | `true`, `0.3` |
| `indicator` | `true` (state dot under `screen:OUTPUT`); `false` turns it off; `{corner: bottom-right\|bottom-left\|top-right\|top-left, offset: [x, y]}` places it, `true` is `{corner: bottom-right, offset: [12, 12]}` |
| `indicator_clients` | `[assistant, construct, mc]` (the client names that may claim the indicator and answer every question with `confirm.answer`, also one about a security key, section 5; a security key) |
| `system_prompt`, `context_docs` | `""`: the built-in prompt and documents |
| `prompt_file` | `~/.config/chora/voice-prompt.md` |
| `context_tokens`, `reply_reserve_tokens` | `0` (ask the server), `1024` |
| `tool_rounds`, `old_tool_chars`, `history_tokens`, `saved_requests` | `10`, `500`, `24000`, `20` |
| `reasoning_effort` | `none` (`""`: not in the request) |
| `asr_timeout_s`, `tts_timeout_s`, `tool_timeout_s` | `15`, `10`, `30` |
| `llm_first_token_s`, `llm_idle_s`, `llm_total_s` | `30`, `20`, `120` |
| `chora_mcp`, `coder_cmd` | `[choractl]`, `[]` (no coding tools; the task is the last argument) |
| `sandbox_cmd`, `unsandboxed` | `[agent-sandbox.sh]`, `false` (`coder_cmd` and `agent_cmd` run in the sandbox) |
| `agent_cmd`, `agent_projects` | `[]` (no agents; else an ACP command, `{dir}` and `{project}` replaced), `{}` (name: directory, besides the inventory) |
| `agent_voices`, `agent_said_chars`, `agent_permission_s` | `[ryan, vivian, serena, eric]`, `160`, `120` (section 18) |
| `skipped_tools` (globs) | `[subscribe_events, wait_events, capture, "voice.*"]`; they only hide tools: a call of the clients NAME, NAME-hud and NAME-mcp is refused, also through `call_method`, except the settings methods of NAME (section 5) |
| `playback_buffer_ms` | `1000` |
| `phrases` | `llm_down`, `llm_slow`, `tool_rounds`, `asr_failed`, `details`, `agent_asks`, `agent_keys`, `agent_ended`, `settings_set`, `settings_security`, `heard`, `ack`, `ready`, `allowed`, `lost`, `privileged`, `need_key`: English sentences, German with `reply_language: de` |
| `record_dir` | `""` (off; else records sessions for replay) |

`--target NAME` in `capture_cmd` or `playback_cmd` picks a PipeWire
device.

```yaml
confirm:
  - {tool: apply_commands, commands: [remove, close], prompt: "Shall I remove that?"}
  - {tool: load_view, prompt: "Shall I load the view {name}?"}
  - {tool: unload_view, prompt: "Shall I remove the view {name}?"}
  - {tool: inject_input, prompt: "Shall I type or click: {input}?"}
  - {tool: code_task, prompt: "Shall I start the coding task?"}
  - {tool: agent_start, prompt: "Shall I start a helper for {project}?"}
  - {tool: run_program, prompt: "Shall I start the program {program}?"}
  - {tool: configure_output, prompt: "Shall I change the screen to {args}?"}
  - {tool: set_setting, prompt: "Shall I change the setting {key} to {value}?"}
  - {tool: reserve_space, prompt: "Shall I keep space free on the screen: {args}?"}
  - {tool: effects.burn, prompt: "Shall I burn the windows to ashes?"}
  - {tool: call_method, method: burn, prompt: "Shall I burn the windows to ashes?"}
  - {tool: "*.restart", prompt: "Shall I restart the plugin?"}
  - {tool: call_method, method: "*restart", prompt: "Shall I restart the plugin {client}?"}
```

The grant `methods.privileged` opens every privileged method of every
plugin. `methods.list` sends the flag `privileged` of each export, and
`choractl mcp` puts it in the `_meta` of the tool. So the agent asks
before each tool that is privileged, also by `call_method`, with the
question of the export ("Shall I open the cube?"), and with
`phrases.privileged` ("Shall I run app open of the plugin mc: app
foot?") when the export has none or the call lacks a parameter that it
names. The detail of the card shows the whole call. No list of methods is kept in the agent. The methods
`window.give`, `agent.set` and `notify.push` are privileged too. In a
prompt, `{client}`, `{method}` and `{params}` name the plugin, the
method and its params. The method is said with spaces ("app open").
The tools `configure_output` and `reserve_space` need the grant
`methods.privileged` of `voice-mcp` too: `choractl grant voice-mcp
methods.privileged`. Without it, chora refuses them with code 4. Each
of them asks with its own `confirm` rule.

Each server (ASR, TTS, LLM) has its own URL, model, key and headers, so
that each one can move to another provider. The key comes from the
variable of `*_api_key_env` or the file of `*_api_key_file`, never from
the settings file, and goes into `Authorization: Bearer KEY`: over HTTP
for the LLM, and in the websocket handshake of the ASR and the TTS, as
the realtime API of OpenAI takes it. The health probes and the live
commands use the same settings. The LLM must speak the OpenAI chat
completions API; other protocols come later. `https://` and `wss://` URLs use TLS
(rustls with ring, system root certificates); `http://` and `ws://` stay
in plain text.

The ASR gets no language with `asr_language: auto`, and `asr_prompt`
with the wake, sleep and stop words and the project names as the
`transcription.prompt` of the session. Gufo honors the prompt: without
it, a TTS clip of "Hallo Chora" came back as "Hello, Cora", with it as
"Hello, Chora" (3 of 3 tries each). On short or quiet sound the ASR
may answer the prompt itself; a transcript with at least half of the
words of the prompt, and at least 4, is dropped as such an echo. The system prompt ends
with a rule to answer in `reply_language`. With `reply_language: de`,
each phrase, confirm prompt, verb of an agent question and coding result
that keeps its English default is German; other languages keep the
English phrases until the settings set them. The default word lists
hold English and German words.

`check()` rejects wrong ranges, empty commands and word lists, a word in
two lists, a `ptt_key` that does not parse, a rule without a prompt, and
both a key variable and a key file for one server.

## 10. Methods and events

| Method of `voice` | Parameters | Result |
|---|---|---|
| `state` | none | the state record below |
| `cancel`, `sleep`, `wake` | none | the new state record |
| `mute` (privileged) | `mic: bool`, `speaker: bool`, each optional | the new state record; refused for a confined caller |
| `indicator.claim` (privileged) | none | `{}`; hides the dot while the caller is connected; refused for a confined caller and for a caller outside `indicator_clients` (section 5) |
| `settings.get`, `settings.set`, `settings.reload` | D62 | D62; the answers of all three show each value of a `*_headers` key as `(hidden)`; `settings.reload` reads the file again after an edit by hand; a change of a security key waits for a key of `confirm_keys` and answers a refusal that says so (section 5) |
| `talk` (privileged) | `down: bool` | PTT from another client, for example `chora-mc`; refused for a confined caller |
| `confirm` (privileged) | `answer: yes\|no` | the new state record; a yes does not answer a question about a security key; refused for a confined caller |
| `confirm.answer` (privileged) | `id` (the text of `voice.confirm`), `yes: bool` | `{}`; answers the open question `id`, also one about a security key; refused for a confined caller, for a caller outside `indicator_clients`, for a connection that did not claim the indicator, and for any other `id` (section 5) |
| `health` | none | the health record of section 6 |
| `clock.step` (privileged) | `ms: number\|null`, `hold?: boolean` | `null`; `choractl record` calls it for each frame. The agent hears and speaks on the wall clock, but an open question waits as much longer as the recording held the scene, and does not end while the scene stands between two steps, so the person of a slow recording has the whole `confirm_timeout_ms` to answer; a step after 10 s (10 min with `hold`) or a step back counts nothing |
| `agent` (privileged) | `tool` (one of the agent tools) and its arguments | the text of the tool (section 18) |
| `agent.read` (privileged) | `name`, `after: int` (default 0) | `{entries: [{seq, role, text}], seq, epoch}`: the entries of the transcript of the agent after `after`, at most 64 KiB of text, oldest first; `seq` is the last one returned, or the current one when none is; `epoch` is the number of this start of the agent, so a reader that sees a new epoch starts its transcript again, and a `seq` below the one it holds in the same epoch is a late answer to ignore; refused for a confined caller (section 18) |
| `agent.cancel` (privileged) | `name` | the text `NAME stops its request`; cancels the running prompt and the queue, as the spoken cancel word does; refused for a confined caller |
| `chat.open` (privileged) | `name` | `{}`; marks a chat of the agent as open for the caller; refused for a confined caller, for an unknown agent and without a caller |
| `chat.close` (privileged) | `name` | `{}`; ends the chat that the caller opened; refused for a confined caller and when the caller has none open |

`mute`, `talk`, `indicator.claim`, `confirm.answer`, `agent.read`, `agent.cancel`,
`chat.open` and `chat.close` are privileged: with them, a
client could unmute the mic, record, or hide the dot, so that the agent
listens without a sign. A client socket needs `methods.privileged` for
them. The export flag cannot depend on `mic`, so muting needs it too.
The plugins chora-mc, chora-xp and chora-construct connect to the main
socket, which may call privileged methods.

The state record: `state`, `since_ms` (time in the state), `seq` (one
more per change), `awake`, `locked` (the session is), `listen` (`always` or `push_to_talk`), `muted: {mic, speaker}`, `turn`,
`last_transcript`, `last_reply`, `queued` (texts that wait), `coder`
(the parameters of `agent.set` for the coder, or null before the first
task), `agents` (the parameters of `agent.set` of each ACP agent) and
`health` (section 6).

HUD: the agent emits client events (D65) on its connection `voice`, so
a HUD subscribes to `voice.*` and needs no polling. Only the client
named `voice` emits them; under another `--name`, the agent emits
none. The subscription `voice.*` also matches a client such as
`voice.evil`, so a subscriber must check that the `client` of each
event is exactly `voice`. The method `state`
stays for a full state record: a HUD that starts, or sees the client
`voice` connect, calls it, so that it shows the current state before
the next event. The agent exports its methods after its `hello`, so the
call may fail at first; chora-assistant repeats it every 250 ms, up to 20
times. The
indicator node signals without a HUD: with `indicator`, a dot of 12
pixels in a corner of the first output, under `screen:OUTPUT`, in the
color of the state (input `pass`), and in that of `sleeping` while a muted mic hears nothing. `offset` is its distance from the
corner. The `hud` thread places it once per connection, and again
when `indicator` changes.

A plugin that shows the state itself hides the dot with the method
`indicator.claim {}` of the client `voice`. The agent records the
client name of the caller. The dot hides while one claimer or more is
connected. On `client.disconnected` of a claimer, the agent drops its
claim. When no claimer is left, the dot comes back. `indicator: false`
turns the dot off for good. The claims do not survive a restart of
the agent. So a plugin claims again on `client.connected` with the
name `voice`, or when it gets its first `voice.*` event.

The events (D65): `voice.state {state, task, said, muted}` on each change
(`state` mapped to the states of mc: `asleep`, `listening`, `thinking`,
`working`, `question`, `speaking`; `task` the request, `said` the last
reply, `muted` the switches `{mic, speaker}` of the method `mute`), `voice.listen {listen}` when the mode changes and once at the start, and `voice.say {state: speaking, text, duration_ms}` for each
sentence when its sound starts, with the length of its PCM (a late
sentence gets the rest of its length). A sentence without sound, as with
the speaker muted or the TTS down, goes out too, with the time to read
it: 60 ms for each character, at least 1.5 s. The state follows it, since
the agent does not speak, and the next request drops those that wait. The data of a helper are those of
`mc agent.set` and `mc hud.say`, and chora-mc subscribes to `voice.*`.
A coding task is a sub-agent: `voice.state {name: coder, state, task,
said}` with `state` `working`, then `done` or `blocked` (failed or
cancelled), `task` the task, and `said` its last step, then its result.
An ACP agent (section 18) is a sub-agent too: `voice.state {name,
state, task, said, voice, plan, question, log, seq, chat}`, and
`voice.remove {name}` when it stops.
The `hud` thread waits for the sound of a sentence and hands the events
to the `chora` thread, which emits them on the connection of the
methods: only that connection has the name `voice`. The `chora` thread
looks for them every 50 ms between the events of chora. Over the rate
limit of the core (D65), the last `state` or `remove` of each name
waits 1 s and goes again, with the states that come meanwhile; a
refused `say` is gone. Another refused event logs at debug level.

## 11. Logging and latency

`tracing` with timestamps to stderr (journald), without colors when
stderr is no terminal, and to `$XDG_STATE_HOME/chora/logs/voice.log`
(see [Logs and problem reports](logs.md)). `RUST_LOG` filters; the default is
`info,tract_linalg=warn`, and rmcp logs warnings and errors only,
whatever `RUST_LOG` says. Below info only the targets of the
service log: a dependency such as rmcp writes the arguments of a tool
call at debug. The lines are plain text in the form
`key=value`: one call site per level in `log.rs` keeps the `tracing`
macros out of the other functions, because clippy counts their expansion
into the cognitive complexity. With `CHORA_VOICE_LLM_DUMP=FILE` the agent
appends each LLM request body and the raw lines of its stream to FILE
(mode 0600), to see what the server got and sent. Each stage logs start
and end with the turn number. No level has text that the person said
or heard: an utterance, words over a reply or queued into its next
round, an ASR echo that drops, a reply sentence, each round of the LLM,
a coding task and its result log only their length (`turn=2 chars=31`).
A tool call logs its name and time, never its arguments or its result.
One summary per turn:

```
turn=17 speech=2.1s asr=380ms llm_first=650ms tts_first=310ms
first_sound=1.43s tools=2/3.4s barge_ins=0 outcome=answered
```

`first_sound` (end of speech to first sound) is the main metric. The gate
logs `turn`, `speech`, `length`, `end_wait` (last speech frame to the
end of the turn) and `awake` per utterance, for example
`turn=2 speech=2816ms length=3872ms end_wait=608ms awake=true`, and a
warning when the VAD is slower than real time. A file with the same record
per turn is not built; `tests/live-gate.sh` reads the log.

## 12. Recording for replay

With `record_dir`, each run writes a directory `DIR/YYYYMMDD-HHMMSS/`
(mode 0700, its files 0600: a recording has the voice of the user):

- `mic.wav`: all mic frames, 24 kHz, without gaps; silence while the mic
  is muted, also for the push-to-talk key.
- `played.wav`: all played sound (earcons and replies), one piece after
  the other.
- `events.jsonl`: one line per gate event and per played piece, with
  the mic sample at which it happened, for example
  `{"at": 48000, "event": "onset"}` and
  `{"at": 96000, "event": "play", "from": 0, "len": 4800}`.

The WAV headers get their lengths at the end; a reader takes a cut file
up to its last whole sample. `chora-voice gate FILE.wav` runs the speech
gate of the settings over a file and prints the utterances.

For replay, a recording directory also holds `labels.txt`: one label
per line, times in s of `mic.wav`, `#` starts a comment.

```text
turn 1.09 2.83   # the user speaks from 1.09 s to 2.83 s
barge 2.08       # the user starts to speak over the agent
```

`chora-voice replay DIR...` runs the gates of the settings over each
recording and prints the metrics of section 13. It reads the `play`
lines of `events.jsonl` and, for the barge-in level, `played.wav`; a
plain clip needs only `mic.wav` and `labels.txt`.

## 13. Tests

`cargo test -p chora-voice` runs the unit tests, the replay of the corpus
and an end-to-end replay through the whole agent against fake servers
(`src/fake.rs`). The tests of
[`services/voice/README.md`](https://github.com/MArpogaus/chora/blob/main/services/voice/README.md#tests)
against live servers run by hand, `live-gate.sh` (WP8) among them.

Subcommands of `chora-voice` for a check by hand, against the servers of the
settings: `roundtrip [TEXT]` (TTS, then its sound to the ASR, with the
latencies), `tts TEXT [--out FILE]`, `asr FILE`, `ask TEXT [--speak] [--yes]`
(one turn with the LLM and the tools of `choractl mcp`), `levels` (mic level
and speech probability twice a second), and `gate` and `replay` (section 12).

The replay feeds the frames at full speed. While the agent plays, only the
barge-in gate listens; a barge-in stops the playback for the rest of the
recording's piece and starts an utterance with the barge-in speech and
`preroll_ms` before it, as the agent does. Its metrics against the labels:

- missed and false turns: a detected turn matches the first unmatched
  labelled turn that it overlaps;
- onset and offset error: detected speech start and last speech frame minus
  the label;
- missed and false barge-ins: a match lies from 0.1 s before to 1 s after the
  label;
- false barge-ins per minute of agent sound, and barge-in latency.

The test `the_corpus_meets_the_thresholds` holds them to thresholds.

The CI corpus (WP3) is `services/voice/tests/data/corpus/` (1.7 MB):
`hallo-chora`, `turns-noise`, `echo-barge` (echo of RMS 150) and `echo-loud`
(echo of RMS 600), the last two with `played.wav`. `uv run tests/corpus.py
ws://HOST:8882/v1/audio/speech/stream` in `services/voice` writes the last
three again with the live TTS (user voices `vivian` and `ryan`, agent voice
`aiden`; noise from a fixed seed). The TTS output changes a little from run
to run, so check the metrics after a new run. Recordings from `record_dir`
stay outside the repo.

## 14. Dependencies and packaging

Crates that the workspace has only for the agent:

| Crate | Why |
|---|---|
| `tract-onnx` 0.22 | Silero VAD in pure Rust. 0.23 needs Rust 1.91; the workspace has 1.89 |
| `tokio-tungstenite` 0.28 (`rustls-tls-native-roots`) | ASR and TTS websockets, fake servers |
| `reqwest` 0.13 (no defaults; `stream`, `rustls-no-provider`) | LLM SSE and TLS (system roots through `rustls-platform-verifier`, the `rustls` ring provider is installed in `main`); chunked HTTP by hand is a bug source. It brings `hyper`, `tower` and `tower-http` (MIT); 0.13 is the version of the optional `rmcp` dependency |

`tract-linalg` builds its kernels with `cc` and needs `ar` at build time.

Not added: `pipewire`, `ort`, a resampler crate, a tokenizer, `regex`,
`hound`, `strsim`. A few lines replace each.

The Silero model (MIT, `LICENSES/MIT-silero-vad.txt`) goes into the
binary with `include_bytes!`. It is `silero_vad_op18_ifless.onnx` of
v6.2.3 (WP0), the export that Silero publishes for runtimes without `If`
support: the exports of v5.1.2 and v4.0 hold nested `If` nodes, tract
analyses both branches of each, and the 8 kHz branch fails. The model takes
576 samples (64 of the frame before, then 512) and a state of `[2, 1, 128]`.
The crate lives in `services/voice/` (D53) as a workspace member.

## 17. Open questions

1. Silero version: v5 and v4 do not load in tract (section 14); v6
   `op18_ifless` does. Keep v6 on tract, or use `ort` with v5?
2. Mic mute: is "PTT still records" correct (section 3)?
3. `pw-record --raw` on the host: does the PipeWire of the host have
   1.4 or later? `pw-record --version` shows it.
4. A recording with the echo canceller on the reference hardware would
   show the real coupling and check the default 0.1 of
   `barge_in_coupling`.
5. The tools connect as `NAME-mcp` (`voice-mcp`), not as `voice`: the
   core refuses a second connection of a name with other `hello` flags
   (the runtime has `resume`, `choractl mcp` has `keep_nodes`). So the
   nodes of the LLM belong to `voice-mcp`, and the grant for the picture
   of `describe_screen` is `choractl grant voice-mcp screen.capture`.
   Keep this, or give `choractl mcp` a flag for the `hello` of the
   runtime?
6. The built-in prompt and documents are about 22700 tokens. A cold
   warm-up took 41 s on Gufo; with the cache 0.2 s to 10 s. Fewer
   sections of `docs/api.md` would make a cold start faster. A turn
   waits for the warm-up.
7. `first_sound` is about 4.8 s after the end of an utterance with one
   tool call; the 1 s playback buffer and the 0.8 s `silence_ms` are a
   third of it. Lower them on the reference hardware?
8. Sub-agents (section 18): should agents start with the voice agent
   (a list of projects and names in the settings), and should they
   survive its restart (a detached supervisor that keeps the ACP
   pipes)? Now they end with it.
9. An ACP agent (opencode 1.19) calls `fs/write_text_file` although
   the client offers no file system; the client answers "method not
   found", and opencode writes the file itself. Offer the file system
   and the terminal of ACP, so that the voice agent sees each write?

## 18. ACP sub-agents

The voice agent manages coding agents that speak the Agent Client
Protocol (ACP, <https://agentclientprotocol.com>): JSON-RPC 2.0 over the
stdin and stdout of the agent, one message per line. Module `agents.rs`.

- Spawn: one long-lived agent per project, by name. Its command line is
  `sandbox_cmd` and `agent_cmd`, with `{dir}` and `{project}` replaced,
  in the directory of the project, in its own process group. Without
  `unsandboxed: true`, `coder_cmd` and `agent_cmd` always run in
  `sandbox_cmd` (default `agent-sandbox.sh`; `dist/sandbox` has a
  minimal one with bubblewrap: project directory writable, own home,
  read-only root, empty `/tmp`, `/run` and runtime directory, no
  network unless `--net`, ACP on stdio without a tty). The sandbox
  must not mount the main socket of chora (`CHORA_SOCKET`) or its
  directory: a client of the main socket can do all that the user can,
  also name itself as a HUD (section 5). The test
  `the_sandbox_hides_the_main_socket` of the voice crate runs a probe in
  `agent-sandbox.sh` when it is on `PATH` and fails when the probe sees
  a socket in `XDG_RUNTIME_DIR` or `CHORA_SOCKET`. Without the script
  it says `skip` on stderr, and with `CI` set it fails; ci.yaml installs
  bubblewrap and puts `dist/sandbox` on `PATH`.
  `unsandboxed: true` skips the sandbox and so this check. The projects:
  `agent_projects` and the directories of the inventory; a name matches
  in any case.
- Protocol: `initialize` (protocol version 1, no file system, no
  terminal), `session/new {cwd, mcpServers: []}`, `session/prompt`
  with one text block, `session/update` notifications
  (`agent_message_chunk`, `tool_call`, `plan`; thoughts and the rest
  are ignored), the request `session/request_permission`, and the
  notification `session/cancel`. Other requests of the agent get
  "method not found". Prompts to a busy agent wait in a queue.
- States for mc: starting `thinking`, ready `idle`, prompt `working`,
  question `question`, end of turn `done`, cancelled `idle`, an error or
  a stop reason other than `end_turn` `blocked`; the end of its process
  `blocked` and the phrase `agent_ended`.
- Speech: at the end of a turn, its last message is spoken in the voice
  of the agent (`agent_voices` in turn, or the `voice` of
  `agent_start`), queued as the coder results: never over the user.
  At most 8 texts wait; more drop the oldest. A new question of an
  agent replaces its question that waits, and a question that the
  agent dropped is not spoken.
  More than `agent_said_chars` characters speak the first sentence and
  `phrases.details`. The history of the LLM gets the spoken text.
- Questions: a permission request is spoken as `agent_asks` ("Atlas
  möchte notes.txt ändern. Erlauben?": the file name of a path title
  and a verb for the kind). It waits from when it is spoken. While
  the agent sleeps, the question shows without a word and waits without an
  end; its time runs from when the agent wakes. The state is `confirming`. Yes and no words, `voice.confirm`, or "NAME, ja"
  answer it, with the exception below; two unclear answers or
  `agent_permission_s` without one are a no. A request of the kind
  `read`, `search` or `think` that offers `allow_once` is a normal
  question. Every other request (a command, a write, a move, a delete,
  a fetch, an unknown kind) and every request without an `allow_once`
  option follows the rule of a security question above: only a key of
  `confirm_keys` or a button of a HUD answers it, and the event
  `voice.confirm` has `physical: true`. A spoken yes, an always word
  and a yes of `voice.confirm` count as nothing, and a yes sounds the
  error earcon and `need_key` ("For this I need a key press or a
  click."); a no answers. The spoken question ends with `agent_keys`
  ("Press Alt+Y for yes or Alt+N for no."), with the keys spelled as the
  card shows them; the card shows the prompt without that sentence and
  names the keys in its own line. The screen shows the whole
  title of the request and its raw input, secrets hidden; a request
  whose detail passes 400 lines or 64 KiB, or holds a character that
  hides or reorders text, is rejected and the agent says so, as the confirmation of the reply refuses a command too long
  to show. The spoken
  title is a file name only for the kinds `edit`, `read`, `delete` and
  `move`. An always word answers no request: the agent never maps it
  to `allow_always`. Yes picks an `allow_once` option, no a
  `reject_once` one; without a fitting option the outcome is
  `cancelled`. A request whose only allowing option is `allow_always`
  is spoken as "Atlas wants to edit notes.txt. Always allow?" ("…
  Immer erlauben?" with `reply_language: de`), and only then a yes
  picks `allow_always`; as it takes a key, the key or a button picks
  it.
- Routing: the LLM gets `agent_list`, `agent_start {project, name?,
  voice?}`, `agent_say {name, text}`, `agent_stop {name}` and
  `agent_status {name?}`, and a part of the prompt. `agent_start` asks
  first (its `confirm` rule). An utterance whose first words are the
  name of an agent goes to it without the LLM: the rest is the prompt,
  a cancel word cancels its prompt and its queue, a yes or no answers
  its question. A name word of five letters or more may differ by one
  edit, a shorter one must be exact ("oder" is not "coder").
- Events: each change of an agent is `voice.state {name, state, task,
  said, voice, plan, question, log}` (`log`: the last 20 lines of its
  transcript, `›` for the user, `⚙` for a tool call, `?` for a
  question); `voice.remove {name}` when it stops. chora-mc shows the
  agents in the status line and the `agents` scene; `mc agent.focus`
  shows one agent with its transcript.
- Transcript and chat: each agent keeps a ring of 500 entries `{seq,
  role, text}`, `role` one of `user` (a prompt), `agent` (its words),
  `tool` (a tool call), `notice` (the end of the agent or the refusal
  of a request, text of the system and not of the agent), `question` (a
  permission request) and `plan`. An entry has at most 16 KiB of text,
  cut with an ellipsis, and a ring holds at most 4 MiB, the oldest
  entries dropped first. The text is hidden as the journal hides it:
  the value of a key such as `token`, `authorization` or `api_key` is
  `(hidden)`. `seq` counts up from 1 for each
  entry of the agent and never repeats while it runs; `voice.state`
  carries the last `seq` and the `epoch` of the start of the agent, so a
  reader pulls with `agent.read {name, after}` when it grew, and again
  from 0 when the epoch changed. `chat.open {name}` marks a chat of the agent as
  open for the caller, and `chat.close {name}` ends it; the chat also
  ends on `client.disconnected` of the caller, when the voice agent
  connects to chora again, and when the caller has not read the agent
  with `agent.read` for 10 minutes. `voice.state` has `chat: true` while any
  chat is open. An agent with an open chat does not speak the end of
  its turn or its notices; its questions are spoken as before. A chat
  sends text and reads text: it answers no question, and a permission
  request keeps the rules above (a key or a button, no always word).
  A caller without these methods, a confined one, gets
  `not for a confined connection`.
- Logs: `$XDG_DATA_HOME/chora/agents/NAME.log` (mode 0600), the stderr
  of the agent and every message (`>` sent, `<` received), with secrets
  hidden as in the transcript.
- Lifetime: `agent_stop` and the end of the voice agent (an error,
  `SIGTERM`, `SIGINT`) send `TERM` to the process group of each agent
  and `KILL` after 5 s. At the end, the voice agent waits until no
  process of these groups and of the coder runs; a zombie counts as
  ended. The agents do not survive a restart.

Tests: `tests/fake-acp.sh` is a fake agent (plan, tool call, question,
long answer); the unit test of `agents.rs` runs it through a prompt, a
yes, the short spoken answer and a stop. Core tests cover the question
in the voice of the agent and the address by name.

## 19. The chat field

`chora-chat` has three modes (`services/voice/chat`).

- `chora-chat [NAME]` is the opener for a launcher or a key. It calls
  `assistant chat.show {name, token}`, with the helper if one is named
  and the `XDG_ACTIVATION_TOKEN` of its environment. It draws nothing.
- `chora-chat --door` prints the word of a helper door and opens
  nothing: `No helper` when the voice agent names no helper or does not
  answer, else the name and the state word of the first helper that is
  not idle, such as `coder · working`. A panel shows it.
- `chora-chat --input NAME` is the text field of the chat view with the
  helper NAME, a layer surface that the host starts, one at a time. It
  draws with `chora-draw` into `wl_shm`, in the font size of the body
  text (14 px at least), uses `text-input-v3` for input methods and the
  data device for a paste.

**The pipe.** The field reads text that it cannot trust (the clipboard,
an input method), so it holds no connection to chora. The host
(`plugins/chora-assistant/src/field.rs`) starts it with a pipe on stdin
and stdout, without `CHORA_SOCKET` and without `XDG_ACTIVATION_TOKEN`,
and the field ignores both. Each line is one JSON object.

- Host to field: `{"place": {...}}`, `{"question": true}`,
  `{"keys": {"yes", "no"}}`, `{"say_failed": "text"}`,
  `{"pick_first": "text"}`, `"clear"`, which empties the draft when the
  chat goes to another helper, `"send"`, which sends the draft as Enter
  does (the Send button of the XP form), `"hide"` and `"quit"`. The host builds
  `question` from `voice.state` of the helper of the field, and `keys`
  from `voice.confirm`.
- Field to host: `{"say": "text"}`, which the host sends with `voice
  agent {tool: agent_say}` (`say_call`), and `{"event": "shown" |
  "keyboard" | "closed" | "height", "data": {...}}`; `height {height}`
  gives the height of the field in logical pixels when it changes, and
  the view keeps that room for it. No event carries text.
- The end of stdin ends the field, and so does the end of its parent
  process (`PR_SET_PDEATHSIG`). The host also holds `chat.open` and
  `chat.close` for the chat; the field never calls them.

A confined caller cannot reach the field: it has no socket, and the
host methods that start and place it are the host's.

**Place.** `place` has `anchor` (`top`, `bottom`, `left`, `right`, or two
of them joined by `_`, such as `bottom_right`), `margin` (top, right,
bottom, left), `width` (1 to 1600, 400 by default), `output`, `scale`
(1 to 4, the pixels of the buffer for each logical pixel), `look` (the
colors `background`, `text`, `border` and `hint` as RGBA) and `token`.
`look.glass` with the RGBA `accent` and `halo` makes the field of a glass
chat: a well with corners of 16 in `background`, 48 high for a line, the
text in Inter 16 on lines of 24, the caret in the accent, and, while the
field has the keyboard, the focus ring of 2 in the accent and the halo of
4 in the 6 pixels around the well.
A new place on the same output only moves the surface; another output
makes a new surface. The draft stays in both cases, because the process
stays.

**Keys.** Enter sends the draft. Shift+Enter breaks a line. The field
grows to four lines, then scrolls. A draft of more than four lines shows
"N lines", and the first Enter shows "Press Enter again to send N
lines"; only the second Enter sends, and any edit between them cancels
it. Esc closes the field and keeps the draft for the next `place`. Ctrl+V
and Shift+Insert paste the text of the selection (64 KiB at most; a
thread reads it, so a slow source does not stop the field). Left, Right,
Home, End, Backspace and Delete edit. Ctrl+. writes the line
`{"event": "stop"}`, and the host stops the helper of the chat with
`agent.cancel`, as the Stop button does; the chat stays open. A key with
Ctrl or Alt is never text. Pasted and composed text pass `chora_kit::chat::sanitize`.

**Keyboard.** The surface is on layer `top` with the keyboard on demand.
It takes the keyboard in two ways: a click on it, and the activation
token of a person's act (a real key or button, see the keyboard rule of
the core in `architecture.md`) that the host hands it with `place`, and
nowhere else. Without a token, or with a token that no real press
stamped, it takes none. Esc destroys the surface, so the window gets the
keyboard back.

**Questions.** The field answers no question. It cannot tell typed text
from pasted or injected text, so a typed yes is no proof. While a
question of its helper waits, Enter keeps the text and the field shows
"Typing does not answer" with the keys of the question. When the
question ends, the text is not sent: it stays as a draft with "Not sent.
Press Enter to send." If `agent_say` fails, the host tells the field,
which gets the text back and says that voice does not answer.

**The host.** `chora-assistant` (`plugins/chora-assistant/src/chat.rs`)
owns the one open chat. Its methods are `chat.show {name, token}` and
`chat.hide`; neither is privileged, so the voice agent may call them.
The host draws the view in the `chat:` look of the folder that shows, at
the edge that `anchor` and `width` name, and puts the field at its
bottom.

- A click on the "Chat ..." row, which every look has but tiling, whose bar
  word of the helper is the door and whose figure opens the chat, shows the numbered
  list: a helper by its name, a project without one as "New helper for
  PROJECT" (`agent_list`). A click on an entry, or its number or name and
  Enter in the field, opens the chat; a project starts its helper first.
  Any other text in the list, also a number that is no entry, comes back
  to the field with `pick_first`,
  which says "Pick a helper first: type its number and press Enter, or
  click it." Close shows in the list and in a chat, Stop only in a chat. `chat.show` with a name opens that chat at once.
- Opening a chat calls `chat.open`, reads the transcript with
  `agent.read` and starts the field. The host reads again when
  `voice.state` of the helper carries a larger `seq`, and every two
  minutes, which keeps the chat alive. A text of the field goes out with
  `agent_say`; if that fails, the field gets it back with `say_failed`.
  When voice does not answer, the header says so.
- A click is an act: the host asks the core for an activation token and
  hands it to the field with `place`, so the field takes the keyboard. A
  token that comes with `chat.show` (from `chora-chat`, started by a key
  or a launcher) is handed on as it is. The voice agent has no token, so
  its `chat.show` shows the view and leaves the keyboard where it is.
- Esc in the field, `chat.hide` and a click on Close end the chat with
  `chat.close`. The field process stays, and so does its draft: Esc
  closes the surface itself, and the host tells the field `"hide"` for
  the others. A field that dies is started again at once. A `chat.show`
  for another helper without a token, as the voice agent sends it, leaves
  an open chat alone; with the token of an act it replaces it.
- Rule *voice opens the chat*: both methods refuse a caller on a
  confined connection, because the host acts in its own name, except
  the tool connection of the voice agent that the host follows
  (`NAME-mcp`, `voice-mcp` by default), so that "show the chat with
  Atlas" works by voice. The host drops the token of a confined caller,
  so such a `chat.show` never moves the keyboard. If voice does not answer, the host asks again
  every 5 s and opens the chat again; a helper that voice does not know
  or that ended has its own line.
- A switch of look places the same field again in the new look, keeps the
  transcript and the draft, and moves nothing else. The context holds
  while the field has the keyboard.
- A question shows as the host's card. It appears inside the chat view if
  the view is open when the question starts, else at the figure, and it
  stays there until it ends. A chat that opens later shows "A question is
  waiting." as its header. While a question waits, the view shows the
  line that typing does not answer, with the keys.
- The lines of the view come from `chora_kit::chat`: the text of an
  agent is cleaned, drawn under the name of its helper, and never makes a
  card. Only an entry of role `question` is drawn as a question.

Tests: the unit tests of `chat.rs`, `tests/gate-chat.sh` (one event
script, the same visible lines in each HUD folder named on its command
line), the cells `chat-*` of `tests/gate-hud.sh`, and the unit tests of the crate and of `field.rs` (the field process
has no `CHORA_SOCKET`), and `tests/chat.sh`, which runs the field beside
a window and the fake agent in a headless session, with
`tests/chat-host.py` as the host. A headless session has no device, so a
real press is missing there: the script checks that a click takes the
keyboard and that a token without a real act does not. The token of a
real act is a test of the core.
