//! The host side of the chat: the methods `chat.show` and `chat.hide`,
//! the connection to voice and the core that the session reaches through
//! [`Outside`], the field program, and the steps that keep view, field and
//! context together. The "Chat ..." row is drawn here too.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use super::{
    Frame, Link, Outside, client_box, colours, held_box, rgba, slot_box,
    view::{
        CHAT, CLOSE, GAP, LINE, NEWER, OLDER, PAD, ROW, SEND, STOP, create, image, pick_of,
        refuses_injected, style_of,
    },
};
use crate::{
    Agent,
    assistant::{self, origin},
    config::Values,
    field::Field,
    rows,
};
use chora_draw::{
    bubble::Style,
    text::{Font, Text},
    theme::Picture,
};
use chora_kit::{
    conn::Conn,
    hud::ChatStyle,
    hud::{Anchor, Chat as Look},
    runtime,
    words::{Language, Word},
    zoom,
};
use chora_scene::{
    Command, InputMode, NodeKind, PropsUpdate,
    ipc::{ClientError, RpcError},
};

use serde_json::{Value, json};

/// How long the chat goes without a pull before the host reads again: voice
/// ends a chat that nobody reads for ten minutes.
const KEEPALIVE: Duration = Duration::from_secs(120);

/// The data of `assistant.chat.keyboard` when the keyboard of the field
/// differs from what was told last.
fn keyboard_change(told: &mut bool, now: bool) -> Option<Value> {
    if *told == now {
        return None;
    }
    *told = now;
    Some(json!({"on": now}))
}

/// The time of the next pull that keeps the chat alive.
fn due(last: Instant) -> Instant {
    last + KEEPALIVE
}

/// A word of a row and its colour; none is the text colour of the chat.
type Tinted = (String, Option<[u8; 3]>);

/// The group of the "Chat ..." row under `screen:OUTPUT`.
pub const ROW_GROUP: &str = "hud-rows";
/// How often the host looks at the field while a chat is open.
const FIELD_POLL: Duration = Duration::from_millis(100);
/// How often the host asks voice again while it does not answer.
const RETRY: Duration = Duration::from_secs(5);

/// The parameters of `chat.show`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowParams {
    pub name: Option<String>,
    pub token: Option<String>,
}

/// The methods that the host exports for the chat. Neither is privileged:
/// the voice agent may call them, so "show the chat with Atlas" works by
/// voice.
#[must_use]
pub fn exported() -> Vec<chora_scene::ipc::ExportMethod> {
    vec![
        runtime::method(
            "chat.show",
            "Shows the chat with the helper name, or the list of helpers without a name. \
             token is the activation token of the act of a person.",
            json!({"name": {"type": "string"}, "token": {"type": "string"}}),
            &[],
        ),
        runtime::method(
            "chat.hide",
            "Closes the chat and its field.",
            json!({}),
            &[],
        ),
    ]
}

/// The rule *voice opens the chat*: a confined caller may show and close
/// the chat only when it is the tool connection of the voice agent that
/// the host follows, `VOICE-mcp`, so that "show the chat with Atlas" works
/// by voice (F1). Every other confined caller is refused: the host acts in
/// its own unconfined name. A confined caller never hands over a token
/// (see [`token_of`]).
///
/// # Errors
///
/// The caller is confined and not the tools of `voice`.
pub fn guard(method: &str, (confined, caller): (bool, &str), voice: &str) -> Result<(), RpcError> {
    if confined && caller != format!("{voice}-mcp") {
        return Err(RpcError::rejected(format!(
            "{method}: not for a confined connection"
        )));
    }
    Ok(())
}

/// The activation token of a `chat.show`: only an unconfined caller hands
/// one over, so only the act of the person gives the field the keyboard.
#[must_use]
pub fn token_of(token: Option<String>, confined: bool) -> Option<String> {
    token.filter(|_| !confined)
}

/// The event of the notification server when it listens: a late reader
/// of `assistant.chat`.
pub const NOTIFY_READY: &str = "notify.ready";

/// What `assistant.chat` said last: open, with whom, where, and the box
/// of the open view on that output, which a notice does not cover.
pub type Announced = (bool, Option<String>, String, Option<[i32; 4]>);

/// The data of `assistant.chat` when it differs from the last one.
pub fn announcement(last: &mut Option<Announced>, now: Announced) -> Option<Value> {
    if last.as_ref() == Some(&now) {
        return None;
    }
    let data = json!({"open": now.0, "name": now.1, "output": now.2, "rect": now.3});
    *last = Some(now);
    Some(data)
}

/// The connection of the host as the session sees voice and the core.
struct Bridge<'a> {
    conn: &'a mut Conn,
    client: String,
}

impl Outside for Bridge<'_> {
    fn voice(&mut self, method: &str, params: Value) -> Result<Value, String> {
        (self.conn)
            .call_agent(&self.client, method, params)
            .map_err(|err| format!("{}.{method}: {err}", self.client))
    }

    fn token(&mut self) -> Option<String> {
        let answer: Value = self.conn.call("activation.token", Value::Null).ok()?;
        answer["token"].as_str().map(str::to_owned)
    }

    fn start_field(&mut self) -> Result<Box<dyn Link>, String> {
        let exe = std::env::current_exe().ok();
        let program = exe
            .as_deref()
            .and_then(std::path::Path::parent)
            .map(|dir| dir.join("chora-chat"))
            .filter(|path| path.exists())
            .unwrap_or_else(|| "chora-chat".into());
        let mut command = std::process::Command::new(program);
        command.args(["--input", "chat"]);
        let field = Field::start(command).map_err(|err| format!("chora-chat: {err}"))?;
        Ok(Box::new(field))
    }
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "the width of a label is a few hundred pixels"
)]
fn text_pixels(width: f64) -> i32 {
    width.ceil() as i32
}

/// The client name of the voice agent.
fn voice_client(voice: Option<&(String, &'static str)>) -> String {
    voice.map_or_else(|| "voice".to_owned(), |(client, _)| client.clone())
}

/// The `chat:` values of the folder on the screen.
fn chat_look(values: &Values) -> Look {
    values.chat()
}

/// The rows by id, each with its text and its words in their colours:
/// the "Chat ..." row, then the helpers; none while the chat is `open`,
/// whose header names its helper and which the rows would cover, none
/// when the figure opens the chat, the one way in, and none when the
/// folder names a slot, whose client draws the door and the helpers.
fn row_lines(
    language: Language,
    helpers: &BTreeMap<String, rows::Helper>,
    values: &Values,
    open: bool,
) -> Vec<(String, String, Vec<Tinted>)> {
    if open || values.chats || values.slot {
        return Vec::new();
    }
    let (most, tints) = values.helpers;
    let label = Word::ChatRow.text(language).to_owned();
    let chat = (ROW.to_owned(), label.clone(), vec![(label, None)]);
    let helpers = rows::rows(language, helpers, most).into_iter().map(|row| {
        let text = row.text();
        let words = [
            (row.name, tints.text),
            (row.state, tints.accent),
            (row.task, tints.muted),
        ];
        let shown = words.into_iter().filter(|(word, _)| !word.is_empty());
        (row.id, text, shown.collect())
    });
    std::iter::once(chat).chain(helpers).collect()
}

impl Agent {
    /// Where the chat shows now: the output of the focus.
    pub fn chat_frame(&mut self) -> Result<Option<Frame>, ClientError> {
        let Some((output, scale)) = self.output()? else {
            return Ok(None);
        };
        self.theme.set_scale(scale);
        let frame = Frame {
            output: output.name.clone(),
            size: output.size,
            area: assistant::work_area(&output),
            slot: self.slot_for(&output.name),
            clear: self
                .assistant
                .as_ref()
                .map(crate::assistant::Assistant::reach)
                .into_iter()
                .chain(self.chat_row)
                .collect(),
            look: chat_look(&self.values),
            ring: match &self.values.figure {
                crate::config::Figure::Sheet { sheet, .. } => Some(*sheet),
                crate::config::Figure::Dot => None,
            },
            dark: self.values.dark,
            percent: self.percent,
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a scale of 1 to 4"
            )]
            scale: (scale / self.zoom()).ceil().clamp(1.0, 4.0) as u32,
            card: (self.card.as_ref())
                .filter(|shown| shown.output == output.name)
                .map(|shown| {
                    crate::card::rect(&self.card_theme, shown, self.language, output.size)
                }),
            tip: self
                .assistant
                .as_ref()
                .map(crate::assistant::Assistant::tip),
            field: self.chat.field_height(),
            lift: self.chat.card_room(),
        };
        self.chat_seen = Some(frame.clone());
        Ok(Some(frame))
    }

    /// The camera of the construct stands in the virtual output `output`
    /// (empty: in none). Its boxes are places of the screen while it fills
    /// the screen pixel by pixel, so the chat and a card take them.
    pub fn look_within(&mut self, output: &str) -> Result<(), ClientError> {
        let within = if output.is_empty() {
            None
        } else {
            let outputs = self.rt.outputs()?;
            let size = |name: &str| outputs.iter().find(|o| o.name == name).map(|o| o.size);
            let screen = size(&self.switcher.applied().output).or_else(|| {
                outputs
                    .iter()
                    .find(|o| o.is_virtual != Some(true))
                    .map(|o| o.size)
            });
            (size(output) == screen).then(|| output.to_owned())
        };
        if within == self.within {
            return Ok(());
        }
        self.within = within;
        self.chat_restyle()?;
        let commands = self.card_takes_slot()?;
        self.apply(commands)
    }

    /// The box of the slot on an output, while the folder on the screen
    /// names a slot.
    pub fn slot_for(&self, output: &str) -> Option<[i32; 4]> {
        self.box_on(self.slot.as_ref(), output)
    }

    /// A box that a client holds on an output, or on the one that fills it.
    fn box_on(&self, held: Option<&super::Held>, output: &str) -> Option<[i32; 4]> {
        let slot = chat_look(&self.values).slot;
        (std::iter::once(output).chain(self.within.as_deref()))
            .find_map(|on| held_box(held, slot.as_deref(), on))
            .map(|sides| sides.map(|side| zoom::units(side, self.zoom())))
    }

    /// The box that the client of the slot keeps for the spoken line on
    /// the output of the figure.
    pub fn line_box(&self) -> Option<[i32; 4]> {
        self.box_on(self.line_slot.as_ref(), &self.switcher.applied().output)
    }

    /// The rects, on an output, of the texts that the other servers draw
    /// there: what the pill must not stand over when it steps aside of the
    /// chat panel (rmmr2-1).
    fn texts_of_others(&mut self, output: &str) -> Vec<[i32; 4]> {
        let query = chora_scene::ipc::Query {
            selector: "kind:text".into(),
            filter: Some(chora_scene::ipc::Filter {
                visible: true,
                ..chora_scene::ipc::Filter::default()
            }),
        };
        let nodes: Vec<Value> = (self.rt.conn)
            .call("scene.query", query)
            .unwrap_or_default();
        let others = nodes
            .iter()
            .filter(|n| n["owner"].as_str().is_some_and(|o| o != crate::NAME));
        others
            .filter_map(|n| {
                let rect = n["rects"][output].as_array()?;
                let sides =
                    <[f64; 4]>::try_from(rect.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
                        .ok()?;
                #[allow(clippy::cast_possible_truncation, reason = "pixels of an output")]
                Some(sides.map(|v| (v / self.zoom()).round() as i32))
            })
            .collect()
    }

    /// Draws the view again, and tells the context and the drawer of mc.
    pub fn chat_draw(&mut self) -> Result<(), ClientError> {
        let Some(frame) = self.chat_frame()? else {
            return Ok(());
        };
        let top = self.top.is_some();
        let mut commands = self
            .chat
            .commands(&mut self.theme, &frame, (self.language, top));
        let open = self.chat.is_open();
        commands.extend(self.shown_figure());
        let (anchor, _) = frame.look.place();
        let at_edge = matches!(anchor, Anchor::Left | Anchor::Right)
            && frame.look.style == ChatStyle::Plain
            && frame.slot.is_none();
        let panel = (open && at_edge).then(|| frame.rect());
        let texts = if panel.is_some() {
            self.texts_of_others(&frame.output)
        } else {
            Vec::new()
        };
        let (theme, language) = (&self.card_theme, self.language);
        let moved = self.assistant.as_mut().and_then(|figure| {
            let area = figure.area();
            let badge = (self.badge).then(|| crate::card::badge_size(theme, language, area));
            figure.clear_of(panel, &texts, badge)
        });
        if moved.is_some() {
            commands.extend(moved);
            commands.extend(self.badge_follows()?);
        }
        commands.extend(self.card_follows()?);
        commands.extend(self.card_clears(panel)?);
        self.apply(commands)?;
        self.chat.restyle(&frame);
        self.switcher
            .set_chat(self.chat.is_open(), chora_kit::clock::now());
        let was_open = self.announced.as_ref().is_some_and(|(open, ..)| *open);
        self.chat_announce(&frame)?;
        if self.chat.is_open() != was_open {
            let mut commands = self.sync_row()?;
            commands.extend(self.chat_toggled(self.chat.is_open(), chora_kit::clock::now()));
            self.apply(commands)?;
        }
        Ok(())
    }

    fn chat_announce(&mut self, frame: &Frame) -> Result<(), ClientError> {
        let now = (
            self.chat.is_open(),
            self.chat.helper().map(str::to_owned),
            frame.output.clone(),
            (self.chat.is_open()).then(|| zoom::pixels(frame.rect(), self.zoom())),
        );
        let Some(data) = announcement(&mut self.announced, now) else {
            return Ok(());
        };
        let emit = json!({"event": "assistant.chat", "data": data});
        self.rt.conn.call::<_, Value>("events.emit", emit).map(drop)
    }

    /// Shows the chat with `name`, or the list.
    ///
    /// # Errors
    ///
    /// The field does not start or the socket fails.
    pub fn chat_show(&mut self, name: Option<&str>, token: Option<&str>) -> Result<(), String> {
        self.go_to_the_person().map_err(|err| err.to_string())?;
        let frame = self
            .chat_frame()
            .map_err(|err| err.to_string())?
            .ok_or("no output shows the chat")?;
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        self.chat.show(&mut bridge, name, token, &frame)?;
        self.chat_pulled = Instant::now();
        self.chat_draw().map_err(|err| err.to_string())
    }

    /// Applies [`guard`] to the caller of `method`; answers whether the
    /// caller is confined.
    ///
    /// # Errors
    ///
    /// The rule refuses the caller.
    pub fn chat_guard(&self, method: &str) -> Result<bool, RpcError> {
        let confined = self.rt.confined_call;
        let voice = voice_client(self.voice.as_ref());
        guard(method, (confined, &self.rt.caller), &voice)?;
        Ok(confined)
    }

    /// Closes the chat.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn chat_hide(&mut self) -> Result<(), ClientError> {
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        self.chat.hide(&mut bridge);
        self.chat_draw()
    }

    /// The wheel over the view scrolls the transcript.
    pub fn chat_scrolled(
        &mut self,
        node: &str,
        (dy, discrete, source): (f64, [f64; 2], chora_scene::ScrollSource),
    ) -> Result<(), ClientError> {
        let now = chora_kit::clock::now();
        let over = node == CHAT;
        if over && (self.chat).scrolled(|wheel| wheel.steps(dy, discrete, source, now)) {
            self.chat_draw()?;
        }
        Ok(())
    }

    /// A press on a node of the chat: the row, an entry of the list, Stop
    /// or Close. True when the node was one.
    pub fn chat_pressed(&mut self, node: &str, injected: bool) -> Result<bool, ClientError> {
        if injected && refuses_injected(node) {
            return Ok(true);
        }
        if node == ROW {
            self.chat_row()?;
            return Ok(true);
        }
        if let Some(name) = rows::helper_of(node).map(str::to_owned) {
            self.helper_row(&name)?;
            return Ok(true);
        }
        if let Some(index) = pick_of(node) {
            self.chat_pick(index)?;
            return Ok(true);
        }
        match node {
            STOP => {
                let mut bridge = Bridge {
                    conn: &mut self.rt.conn,
                    client: voice_client(self.voice.as_ref()),
                };
                if self.chat.cancel(&mut bridge) {
                    self.chat_draw()?;
                }
                self.chat_refocus();
                Ok(true)
            }
            SEND => {
                self.chat.send_draft();
                self.chat_refocus();
                Ok(true)
            }
            OLDER | NEWER => {
                if self.chat.turned(node == OLDER) {
                    self.chat_draw()?;
                }
                self.chat_refocus();
                Ok(true)
            }
            CHAT => {
                self.chat_refocus();
                Ok(true)
            }
            CLOSE => {
                self.chat_hide()?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// The notification server came (`notify.ready`) after the host: it
    /// hears the look again, which its cards wear, and `assistant.chat`
    /// with the box of an open chat, so that its card steps aside. A
    /// closed chat is not said again, nor is a question that is none: a look gives the keyboard back on it.
    pub fn notify_came(&mut self, event: &str, client: &str) -> Result<(), ClientError> {
        if event != NOTIFY_READY || client != "notify" {
            return Ok(());
        }
        self.switcher.forget_told();
        self.tell_look()?;
        self.card_told = None;
        if !self.chat.is_open() {
            return Ok(());
        }
        let Some(frame) = self.chat_seen.clone() else {
            return Ok(());
        };
        self.announced = None;
        self.chat_announce(&frame)
    }

    /// A press beside the chat, on the card or the badge: a field that had
    /// the keyboard has it again, and a person who writes in a window goes on
    /// there.
    pub fn chat_keeps_keyboard(&mut self) {
        if self.chat.keyboard() {
            self.chat_refocus();
        }
    }

    /// A press on a node of the host while the chat is open: the field has
    /// the keyboard again, with the token of the press.
    pub fn chat_refocus(&mut self) {
        if !self.chat.is_open() {
            return;
        }
        let Some(frame) = self.chat_seen.clone() else {
            return;
        };
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        let token = bridge.token();
        self.chat.refocus(&mut bridge, &frame, token.as_deref());
    }

    /// A click on the "Chat ..." row, or on a figure that opens the chat:
    /// the list.
    pub fn chat_row(&mut self) -> Result<(), ClientError> {
        self.go_to_the_person()?;
        let Some(frame) = self.chat_frame()? else {
            return Ok(());
        };
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        if let Err(err) = self.chat.clicked_row(&mut bridge, &frame) {
            crate::log::log_warn!("chora-assistant: chat: {err}");
        }
        self.chat_draw()
    }

    fn chat_pick(&mut self, index: usize) -> Result<(), ClientError> {
        let Some(frame) = self.chat_frame()? else {
            return Ok(());
        };
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        if let Err(err) = self.chat.clicked_pick(&mut bridge, index, &frame) {
            crate::log::log_warn!("chora-assistant: chat: {err}");
        }
        self.chat_draw()
    }

    /// A voice event for the chat; the view is drawn at the next step.
    pub fn chat_voice(&mut self, event: &str, data: &Value) {
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        self.chat.voice_event(&mut bridge, event, data);
    }

    /// The look of another folder or output: the field moves, the view is
    /// drawn again.
    pub fn chat_restyle(&mut self) -> Result<(), ClientError> {
        if !self.chat.is_open() {
            return Ok(());
        }
        if let Some(frame) = self.chat_frame()? {
            self.chat.restyle(&frame);
        }
        self.chat_draw()
    }

    /// When the host looks at the chat next.
    pub fn chat_due(&self, now: Instant) -> Option<Instant> {
        let retry = self.chat.offline().then(|| self.chat_retried + RETRY);
        self.chat.is_open().then(|| {
            [now + FIELD_POLL, due(self.chat_pulled)]
                .into_iter()
                .chain(retry)
                .min()
                .unwrap_or(now)
        })
    }

    /// Tells with `assistant.door {door}` when the word of the helper door
    /// is not the one that was told last, so that a panel that shows it
    /// changes with the header of the chat and not at its next poll. A
    /// refusal of the core, such as its limit of events per second, is no
    /// error: the next step tells it again.
    ///
    /// # Errors
    ///
    /// The socket fails.
    pub fn announce_door(&mut self) -> Result<(), ClientError> {
        let door = self.presented()["door"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if self.door_told.as_deref() == Some(door.as_str()) {
            return Ok(());
        }
        if self.tells("assistant.door", &json!({"door": door}))? {
            self.door_told = Some(door);
        }
        Ok(())
    }

    /// Emits an event; false when the core refused it.
    fn tells(&mut self, event: &str, data: &Value) -> Result<bool, ClientError> {
        let emit = json!({"event": event, "data": data});
        match self.rt.conn.call::<_, Value>("events.emit", emit) {
            Ok(_) => Ok(true),
            Err(ClientError::Rpc(_)) => Ok(false),
            Err(err) => Err(err),
        }
    }

    /// Tells with `assistant.word {word, muted}` when the word beside the
    /// figure or the badge of a muted mic changed, after it shows: both
    /// change how much room the figure takes, and a look that writes beside
    /// it keeps clear. The word is null without a figure.
    pub fn announce_word(&mut self) -> Result<(), ClientError> {
        let word = self.assistant.as_ref().map(|a| a.label().to_owned());
        let now = (word, self.badge);
        if self.word_told == now {
            return Ok(());
        }
        let data = json!({"word": now.0, "muted": now.1});
        if self.tells("assistant.word", &data)? {
            self.word_told = now;
        }
        Ok(())
    }

    /// Tells with `assistant.question {open, output, rect}` where the card of
    /// a question stands, each time it comes, moves or goes, so that no
    /// other surface covers it.
    pub fn announce_card(&mut self) -> Result<(), ClientError> {
        let key = |card: &crate::card::Shown| (card.output.clone(), card.id.clone(), card.origin);
        let now = self.card.as_ref().map(key);
        if now == self.card_told {
            return Ok(());
        }
        let size = self.output()?.map(|(output, _)| output.size);
        let rect = (self.card.as_ref().zip(size))
            .map(|(card, size)| crate::card::rect(&self.card_theme, card, self.language, size))
            .map(|rect| zoom::pixels(rect, self.zoom()));
        let output = now.as_ref().or(self.card_told.as_ref()).map(|(on, ..)| on);
        let data = json!({"open": now.is_some(), "output": output, "rect": rect});
        let emit = json!({"event": "assistant.question", "data": data});
        self.rt.conn.call::<_, Value>("events.emit", emit)?;
        self.card_told = now;
        Ok(())
    }

    /// Takes what the field told and keeps the chat alive.
    pub fn chat_step(&mut self, now: Instant) -> Result<(), ClientError> {
        let figure = self.shown_figure();
        self.apply(figure.into_iter().collect())?;
        self.announce_word()?;
        self.announce_door()?;
        self.announce_card()?;
        self.announce_keyboard()?;
        if !self.chat.is_open() && !self.chat.keyboard() {
            return Ok(());
        }
        let Some(frame) = self.chat_seen.clone() else {
            return Ok(());
        };
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        let mut changed = self.chat.take_dirty();
        changed |= self.chat.field_events(&mut bridge, &frame);
        if due(self.chat_pulled) <= now {
            self.chat_pulled = now;
            changed |= self.chat.pull(&mut bridge);
        }
        if self.chat.offline() && self.chat_retried + RETRY <= Instant::now() {
            self.chat_retried = Instant::now();
            changed |= self.chat.retry(&mut bridge);
        }
        self.announce_keyboard()?;
        self.announce_door()?;
        if changed {
            self.chat_draw()?;
        }
        Ok(())
    }

    /// Tells with `assistant.chat.keyboard {on}` each time the field got or
    /// lost the keyboard, in their order, so that a test waits for it and
    /// not for a time. A loss and a return that the host reads together
    /// (a click on a node of the host, then the refocus) are both told.
    fn announce_keyboard(&mut self) -> Result<(), ClientError> {
        for on in self.chat.take_keyboard_edges() {
            let Some(data) = keyboard_change(&mut self.keyboard_told, on) else {
                continue;
            };
            let emit = json!({"event": "assistant.chat.keyboard", "data": data});
            self.rt.conn.call::<_, Value>("events.emit", emit)?;
        }
        Ok(())
    }

    /// The "Chat ..." row and one row for each helper, drawn again on the
    /// output of the focus. The rows stack away from the edge of their
    /// anchor, the "Chat ..." row first; a figure that opens the chat
    /// stands in for that row.
    pub fn sync_row(&mut self) -> Result<Vec<Command>, ClientError> {
        let Some((output, scale)) = self.output()? else {
            return Ok(Vec::new());
        };
        self.theme.set_scale(scale);
        let mut commands = Vec::new();
        if self.row.take().is_some() {
            commands.push(Command::Remove {
                id: ROW_GROUP.into(),
                to: None,
            });
        }
        commands.push(Command::Create {
            id: ROW_GROUP.into(),
            kind: NodeKind::Group,
            parent: format!("screen:{}", output.name),
            props: PropsUpdate::default(),
        });
        let lines = row_lines(
            self.language,
            &self.helpers,
            &self.values,
            self.chat.is_open(),
        );
        self.chat_row = None;
        let (anchor, margin) = self.values.rows;
        let area = assistant::work_area(&output);
        let step = LINE + GAP * 3;
        let up = matches!(
            anchor,
            Anchor::BottomLeft | Anchor::Bottom | Anchor::BottomRight
        );
        for (index, (id, text, words)) in (0_i32..).zip(lines) {
            let (path, size) = self.row_picture(&words);
            let [x, y] = origin(anchor, area, size, margin);
            let away = if up { -index * step } else { index * step };
            let at = [x, y + away];
            if id == ROW {
                self.chat_row = Some([at[0], at[1], size[0], size[1]]);
            }
            commands.push(create(
                &id,
                ROW_GROUP,
                image(path, at, &text, InputMode::Accept),
            ));
        }
        if self.top.is_some() {
            commands.push(Command::Move {
                id: crate::card::TOP.into(),
                parent: None,
                index: None,
            });
        }
        self.row = Some(output.name);
        Ok(commands)
    }

    /// The picture of a row: its words, each in its colour or in the text
    /// colour of the chat, with a dot between them; with its size.
    fn row_picture(&mut self, words: &[Tinted]) -> (String, [i32; 2]) {
        let colours = colours(&chat_look(&self.values));
        let (fill, border) = self.values.row_box;
        let plain = style_of(&Look::default(), colours);
        let radius = chat_look(&self.values)
            .radius
            .map_or(8, |r| i32::try_from(r).unwrap_or(8));
        let style = Style {
            radius,
            fill: fill.unwrap_or(plain.fill),
            border: border.unwrap_or(plain.border),
            ..plain
        };
        let mut parts = Vec::new();
        for (index, (word, tint)) in words.iter().enumerate() {
            if index > 0 {
                parts.push((rows::SEPARATOR, colours.text));
            }
            parts.push((word.as_str(), tint.unwrap_or(colours.text)));
        }
        let widths: Vec<i32> = parts
            .iter()
            .map(|(part, _)| text_pixels(self.theme.text_width(part, Font::Body)))
            .collect();
        let size = [widths.iter().sum::<i32>() + 2 * PAD, LINE + GAP * 2];
        let mut picture = Picture::new(size[0], size[1]).svg(style.shape(size, 0));
        let mut x = PAD;
        for ((part, colour), width) in parts.iter().zip(&widths) {
            let place = [x, GAP, *width, LINE];
            picture = picture.text(Text::new(part, Font::Body, rgba(*colour), place));
            x += width;
        }
        (self.theme.render(&picture), size)
    }

    /// A press on the row of a helper opens the chat with it.
    fn helper_row(&mut self, name: &str) -> Result<(), ClientError> {
        let Some(frame) = self.chat_frame()? else {
            return Ok(());
        };
        let mut bridge = Bridge {
            conn: &mut self.rt.conn,
            client: voice_client(self.voice.as_ref()),
        };
        let token = bridge.token();
        if let Err(err) = self
            .chat
            .show(&mut bridge, Some(name), token.as_deref(), &frame)
        {
            crate::log::log_warn!("chora-assistant: chat: {err}");
        }
        self.chat_pulled = Instant::now();
        self.chat_draw()
    }

    /// Subscribes to the event `chat.slot` of the client that the folder
    /// on the screen names, beside the events of the host. The client may
    /// have named its places before, so it hears again that the host is up.
    pub fn watch_slot(&mut self) -> Result<(), ClientError> {
        let wanted = chat_look(&self.values).slot;
        self.switcher
            .set_look_client(wanted.clone(), chora_kit::clock::now());
        if wanted.is_none() || wanted == self.slot_client {
            return Ok(());
        }
        self.slot = None;
        self.line_slot = None;
        let slot = (wanted.iter())
            .flat_map(|client| ["chat", "line"].map(|what| format!("{client}.{what}.slot")));
        let events: Vec<String> = crate::EVENTS
            .iter()
            .map(|event| (*event).to_owned())
            .chain(slot)
            .collect();
        self.rt.subscribe(&events)?;
        self.slot_client = wanted;
        self.tell_ready()
    }

    /// The event `chat.slot` of the client of the slot: the view, or the
    /// card of a question while the chat is closed, moves into its box, or
    /// back when the client takes the box away.
    pub fn slot_event(
        &mut self,
        event: &str,
        client: &str,
        data: &Value,
    ) -> Result<(), ClientError> {
        let slot = chat_look(&self.values).slot;
        let from = (event, client);
        if let Some((output, rect)) = client_box((slot.as_deref(), ".line.slot"), from, data) {
            let next = rect.map(|rect| (client.to_owned(), output, rect));
            let before = std::mem::replace(&mut self.line_slot, next);
            self.go_with_the_place(before.map(|(_, output, _)| output));
            return Ok(());
        }
        let Some((output, rect)) = slot_box(slot.as_deref(), from, data) else {
            return Ok(());
        };

        let next = rect.map(|rect| (client.to_owned(), output.clone(), rect));
        let held = self.slot.as_ref().is_some_and(|(_, on, _)| *on == output);
        if next != self.slot && (next.is_some() || held) {
            self.slot = next;
            self.chat_restyle()?;
            let commands = self.card_takes_slot()?;
            self.apply(commands)?;
        }
        self.placed()
    }

    /// The client of the slot left: its box no longer holds the view.
    pub fn slot_gone(&mut self, client: &str) -> Result<(), ClientError> {
        if self.slot_client.as_deref() != Some(client) {
            return Ok(());
        }
        self.line_slot = None;
        if self.slot.take().is_some() {
            self.chat_restyle()?;
        }
        self.placed()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_keyboard_of_the_field_is_told_once_per_change() {
        let mut told = false;
        assert_eq!(super::keyboard_change(&mut told, false), None);
        assert_eq!(
            super::keyboard_change(&mut told, true),
            Some(serde_json::json!({"on": true}))
        );
        assert_eq!(super::keyboard_change(&mut told, true), None);
        assert_eq!(
            super::keyboard_change(&mut told, false),
            Some(serde_json::json!({"on": false}))
        );
    }

    use super::*;

    #[test]
    fn a_confined_caller_cannot_show_or_hide_the_chat() {
        assert!(guard("chat.show", (true, "agent"), "voice").is_err());
        assert!(guard("chat.hide", (true, "agent"), "voice").is_err());
        assert!(guard("chat.show", (false, "agent"), "voice").is_ok());
    }

    #[test]
    fn the_tools_of_the_voice_agent_may_show_and_close_the_chat() {
        assert!(guard("chat.show", (true, "voice-mcp"), "voice").is_ok());
        assert!(guard("chat.hide", (true, "voice-mcp"), "voice").is_ok());
        assert!(guard("chat.show", (true, "voice-mcp"), "other").is_err());
        assert!(guard("chat.show", (true, "voice-hud"), "voice").is_err());
    }

    #[test]
    fn no_row_stands_over_an_open_chat() {
        let helpers: BTreeMap<String, rows::Helper> =
            [("Atlas".to_owned(), rows::Helper::default())].into();
        let neutral = Values::neutral("sans-serif");
        let ids = |values: &Values, open| -> Vec<String> {
            row_lines(Language::En, &helpers, values, open)
                .into_iter()
                .map(|(id, ..)| id)
                .collect()
        };
        assert_eq!(ids(&neutral, false), [ROW, "hud-row-Atlas"]);
        assert_eq!(ids(&neutral, true), Vec::<String>::new());
        let clip = Values {
            chats: true,
            ..neutral.clone()
        };
        assert_eq!(
            ids(&clip, false),
            Vec::<String>::new(),
            "the figure is the one way in"
        );
        let margin = Values {
            slot: true,
            ..neutral
        };
        assert_eq!(
            ids(&margin, false),
            Vec::<String>::new(),
            "the client of the slot draws the door and the helpers"
        );
    }

    #[test]
    fn mc_hears_of_a_chat_that_moves_to_another_output() {
        let mut last = None;
        let rect = Some([856, 24, 400, 752]);
        let first = (true, Some("atlas".to_owned()), "DP-1".to_owned(), rect);
        assert!(announcement(&mut last, first.clone()).is_some());
        assert!(announcement(&mut last, first).is_none());
        let moved = (true, Some("atlas".to_owned()), "DP-2".to_owned(), rect);
        let said = announcement(&mut last, moved).unwrap();
        assert_eq!(said["output"], "DP-2");
        assert_eq!(said["rect"], json!([856, 24, 400, 752]));
    }

    /// The voice side answers an `agent` method after 900 ms, inside its own
    /// one-second bound: the chat sees the answer, so that it does not
    /// count a sent request as failed and send it again.
    #[test]
    fn an_agent_answer_inside_its_bound_is_not_a_failure() {
        let core = chora_kit::testing::FakeCore::start();
        core.respond(|method, _| {
            (method == "methods.call").then(|| {
                std::thread::sleep(std::time::Duration::from_millis(900));
                serde_json::json!({"ok": true})
            })
        });
        let mut conn = core.connect("chat-host");
        let mut bridge = Bridge {
            conn: &mut conn,
            client: "voice".to_owned(),
        };
        let answer = bridge.voice("agent.read", serde_json::json!({}));
        assert!(answer.is_ok(), "{answer:?}");
    }
}
