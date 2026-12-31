//! The bar, theme, chip and key list that tiling draws over the windows.

use crate::{
    ANSWER_CHECK, Action, CHIP_TIME, HINT_AGAIN, HINT_TIME, PANEL_UNIT, THEME_CHECK, Tiling,
    WALLPAPER_UNIT, card::CARD, config::Own, dress, keys, layout::Layout, strip::STRIP, theme,
    wm::OutputTags,
};
use chora_kit::{
    actions::System,
    keysheet,
    wm::open::{Kind, Surface},
    zoom::{enlarge, fitting},
};
use chora_scene::{Command, Event, PropsUpdate, ipc::ClientError};

use serde_json::{Value, json};

/// What the panel shows of tiling: the layout and the number of the hidden
/// windows of each output, the keys that the tooltip of the layout names,
/// and the tags.
type BarState = (Vec<(Layout, usize)>, [Option<String>; 2], Vec<OutputTags>);

/// What the panel was last told.
#[derive(Default)]
pub(super) struct PanelNews {
    /// What it shows of tiling; none before the first time.
    pub(super) bar: Option<BarState>,
    /// The outputs of the core, of every look.
    pub(super) screens: std::collections::HashSet<String>,
}

/// How long the system is not asked for its colour scheme while it tells of
/// no change: a question starts up to two programs.
const ASK_AGAIN: std::time::Duration = std::time::Duration::from_secs(30);

/// What tiling told the HUD host and asked the system about the scheme.
#[derive(Default)]
pub(super) struct SchemeNews {
    /// The scheme that the host was last told.
    told: Option<theme::Scheme>,
    /// The desktop told of a change ([`theme::watch`]).
    pub(super) changed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// When the system was last asked.
    asked: Option<std::time::Instant>,
}

impl SchemeNews {
    /// The next look asks the system, whenever it was asked before.
    pub(super) fn ask_next(&mut self) {
        self.asked = None;
    }

    /// Whether to ask the system now: after a change, or after a long time
    /// in case the desktop tells of none.
    fn due(&mut self, now: std::time::Instant) -> bool {
        let told = std::sync::atomic::Ordering::Relaxed;
        let changed = self.changed.swap(false, told);
        let due = changed || self.asked.is_none_or(|at| now >= at + ASK_AGAIN);
        if due {
            self.asked = Some(now);
        }
        due
    }
}

/// Has the bar ask for the volume after a key or the slider changed it, as
/// its own wheel does. It asks only every 5 seconds without `pw-dump`.
pub(super) fn push_volume() {
    push("RTMIN+3");
}

/// Sends a signal to the waybar of the panel, if one runs.
fn push(signal: &str) {
    if let Some(pid) = theme::companion("waybar", "waybar") {
        theme::signal(pid, signal);
    }
}

impl Tiling {
    /// When the loop must wake without an event: the next frame of an
    /// effect, or the end of the layout chip.
    pub(super) fn wake(&self, frame: std::time::Instant) -> Option<std::time::Instant> {
        let frame = self.effects.animating().then_some(frame);
        let held = (self.held.values().chain(self.leaving.values()))
            .min()
            .copied()
            .into_iter()
            .chain(self.snapshots.next())
            .min()
            .map(chora_kit::clock::real);
        let room = self.bar_room.wake();
        let card = self.card.as_ref().map(|card| card.check);
        [frame, self.chip_until, self.theme_check, room, held, card]
            .into_iter()
            .flatten()
            .min()
    }

    /// Takes the colours of the theme and writes the files of the flavor
    /// that carry them; `reload` asks the panel to read its style again,
    /// which it must when the colours, the hours of the clock or the text
    /// size changed under it, and the wallpaper
    /// to start again when the scheme changed. A panel or wallpaper that
    /// `waybar.sh` or `wallpaper.sh` runs gets `SIGUSR2`, else the unit is
    /// reloaded or restarted; without a user manager there is nothing
    /// to do. The open terminals take the new scheme.
    pub(super) fn apply_theme(&mut self, reload: bool) {
        let dark = self.settings.value.common.system.appearance.dark;
        let scheme = theme::scheme(dark, self.system);
        let colors = self.settings.value.look.palette.over(scheme);
        let system = &self.settings.value.common.system;
        let percent = system.appearance.percent();
        let bar = (system.clock.hours, percent);
        let changed = colors != self.colors || bar != self.bar_reads;
        self.bar_reads = bar;
        let new_scheme = scheme != self.scheme;
        self.theme_check = dark
            .is_none()
            .then(|| std::time::Instant::now() + THEME_CHECK);
        self.scheme = scheme;
        self.colors = colors;
        if self.scheme_news.told != Some(scheme) && self.name_theme().is_ok() {
            self.scheme_news.told = Some(scheme);
        }
        let Some(dir) = theme::default_dir() else {
            return;
        };
        if let Err(err) = theme::apply(&dir, &self.settings.value.look.palette, scheme, percent) {
            crate::log::log_warn!("chora-tiling: the files of the theme: {err}");
            return;
        }
        let user_unit = |verb: &str, unit: &str| {
            let _ = std::process::Command::new("systemctl")
                .args(["--user", "--no-block", verb, unit])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        };
        if reload && changed {
            self.bar_room.leaves();
            match theme::companion("panel", "waybar.sh") {
                Some(pid) => theme::signal(pid, "USR2"),
                None => user_unit("reload", PANEL_UNIT),
            }
        }
        if reload && new_scheme {
            crate::terminal::switch(&dir.join("foot.ini"), scheme);
            match theme::companion("wallpaper", "wallpaper.sh") {
                Some(pid) => theme::signal(pid, "USR2"),
                None => user_unit("restart", WALLPAPER_UNIT),
            }
        }
    }

    /// Asks the system for its colour scheme when it is time, in a thread
    /// so that the loop never waits for the answer, and takes the new
    /// colours of the theme when the answer changed them.
    pub(super) fn follow_system(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        use std::sync::mpsc::TryRecvError;
        if self.settings.value.common.system.appearance.dark.is_some() {
            if self.theme_check.is_none_or(|at| now < at) {
                return Ok(());
            }
            self.theme_check = None;
            return self.retheme();
        }
        let Some(query) = &self.theme_query else {
            if self.theme_check.is_none_or(|at| now < at) {
                return Ok(());
            }
            if !self.scheme_news.due(now) {
                self.theme_check = Some(now + THEME_CHECK);
                return Ok(());
            }
            let (send, receive) = std::sync::mpsc::channel();
            let ask = self.ask_system;
            std::thread::spawn(move || {
                let _ = send.send(ask());
            });
            self.theme_query = Some(receive);
            self.theme_check = Some(now + ANSWER_CHECK);
            return Ok(());
        };
        match query.try_recv() {
            Ok(answer) => self.system = answer,
            Err(TryRecvError::Empty) => {
                self.theme_check = Some(now + ANSWER_CHECK);
                return Ok(());
            }
            Err(TryRecvError::Disconnected) => {}
        }
        self.theme_query = None;
        self.retheme()
    }

    /// Takes the colours of the theme again and, when they changed, draws
    /// the windows and the key list anew.
    fn retheme(&mut self) -> Result<(), ClientError> {
        let before = self.colors.clone();
        self.apply_theme(true);
        if self.colors != before {
            self.sent.clear();
            self.recolor_from = Some(before);
            self.still = true;
            let done = self.relayout();
            self.still = false;
            self.recolor_from = None;
            done?;
            self.redraw_sheets()?;
        }
        Ok(())
    }

    /// Handles one event, and tells the panel what changed with it. The
    /// panel hears of every output here, also of one that `--output` leaves
    /// to another look, which `runtime::dispatch` keeps from the plugin.
    pub(super) fn hear(&mut self, event: Event) -> Result<(), ClientError> {
        self.tell_panel(&event);
        chora_kit::runtime::dispatch(self, event)?;
        self.push_bar();
        Ok(())
    }

    /// Tells the panel at once when the tags or the layout changed, with
    /// `SIGRTMIN+1` to waybar, which the modules of the tags and of the
    /// layout answer by asking again; without a panel nothing happens.
    pub(super) fn push_bar(&mut self) {
        if !self.bar_changed() {
            return;
        }
        push("RTMIN+1");
    }

    /// Tells the panel at once when an event changed what else it shows;
    /// without a panel nothing happens. The word of the helper door, also
    /// when the assistant went, is `SIGRTMIN+2` to waybar, another look
    /// that came or went is `SIGRTMIN+4`; the module of each asks again.
    /// An output that came or went is `SIGUSR1` to `waybar.sh`, which reads
    /// the outputs of tiling again.
    pub(super) fn tell_panel(&mut self, event: &Event) {
        let screens = match event {
            Event::OutputChanged { output } => self.panel.screens.insert(output.name.clone()),
            Event::OutputRemoved { name } => self.panel.screens.remove(name),
            Event::Emitted { event, client, .. }
                if event == "assistant.door" && client == "assistant" =>
            {
                return push("RTMIN+2");
            }
            Event::ClientDisconnected { name } if name == "assistant" => return push("RTMIN+2"),
            Event::ClientConnected { name } | Event::ClientDisconnected { name }
                if crate::looks::OTHERS.contains(&name.as_str()) =>
            {
                return push("RTMIN+4");
            }
            _ => false,
        };
        if screens && let Some(pid) = theme::companion("panel", "waybar.sh") {
            theme::signal(pid, "USR1");
        }
    }

    /// Names the theme to the HUD host, which colours its panels, chat and
    /// question card by it.
    pub(super) fn name_theme(&mut self) -> Result<(), ClientError> {
        let dark = self.scheme == theme::Scheme::Ink;
        let look = chora_kit::hud::look_theme_event(dark);
        self.rt.conn.call::<_, Value>("events.emit", look).map(drop)
    }

    /// Whether the layout or the tags differ from what the panel was last
    /// told; takes the new state.
    pub(super) fn bar_changed(&mut self) -> bool {
        let keys = [&Own::NextLayout, &Own::RestoreMinimized].map(|act| self.key_of(act));
        let state = (self.wm.layouts(), keys, self.wm.tags());
        if self.panel.bar.as_ref() == Some(&state) {
            return false;
        }
        self.panel.bar = Some(state);
        true
    }

    /// Shows the chip that names the layout of the current tag for 700 ms.
    pub(super) fn show_chip(&mut self) -> Result<(), ClientError> {
        let Some((layout, _)) = self.wm.current() else {
            return Ok(());
        };
        let lang = chora_kit::words::Language::of_session();
        self.show_words(keys::layout_word(layout, lang), CHIP_TIME)
    }

    /// Says on the chip that nothing is bound to the chord `binding`, and
    /// which key shows them all: for 8 seconds (slow eyes and a look 4.3 s after the key can read it), at most once in 10 seconds,
    /// and not while the key list shows. The key stays swallowed.
    pub(super) fn hint_unbound(&mut self, binding: &str) -> Result<(), ClientError> {
        let now = std::time::Instant::now();
        let due = self
            .hinted
            .is_none_or(|at| now.duration_since(at) >= HINT_AGAIN);
        if self.sheet_open() || !due {
            return Ok(());
        }
        self.hinted = Some(now);
        let config = &self.wm.config;
        let keys = (config.common.bindings.iter())
            .filter(|(_, action)| **action == Action::System(System::Keys))
            .map(|(text, _)| text.as_str());
        let help = keysheet::list_key(keys)
            .and_then(|text| config.binding(text).ok())
            .map(|b| b.to_string());
        let language = chora_kit::words::Language::of_session();
        let chord = keysheet::chord(binding);
        let words = match help {
            Some(help) => chora_kit::words::say(
                language,
                chora_kit::words::Word::KeyUnbound,
                &[("chord", &chord), ("key", &keysheet::chord(&help))],
            ),
            None => chora_kit::words::say(
                language,
                chora_kit::words::Word::KeyUnboundBare,
                &[("chord", &chord)],
            ),
        };
        self.show_words(&words, HINT_TIME)
    }

    /// Shows the chip with `word` in the middle of the current output for
    /// `time`; a chip that still shows gives way to it.
    pub(super) fn show_words(
        &mut self,
        word: &str,
        time: std::time::Duration,
    ) -> Result<(), ClientError> {
        let Some((output, size, zoom)) = self.sheet_room([1.0; 2]) else {
            return Ok(());
        };
        let mut commands = Vec::new();
        if self.chip_until.is_some() {
            commands.push(Command::Remove {
                id: keys::CHIP.into(),
                to: None,
            });
        }
        commands.extend(keys::chip(
            &format!("screen:{output}"),
            size,
            word,
            &self.colors,
        ));
        enlarge(&mut commands, keys::CHIP, zoom);
        self.chip_until = Some(std::time::Instant::now() + time);
        if self.apply_report(commands)? {
            let guess = keys::guess(word);
            let measured = self.measured(&format!("{}-word", keys::CHIP), zoom);
            let animate = self.wm.config.animates();
            self.apply(keys::chip_fit(size, measured.unwrap_or(guess), animate))?;
        }
        Ok(())
    }

    /// The current output for a sheet that needs `need` of it: its name, its
    /// size in the units of the sheet, and how many times its own size the
    /// sheet shows, by the text size of the person.
    pub(super) fn sheet_room(&self, need: [f64; 2]) -> Option<(String, [f64; 2], f64)> {
        let (output, size) = self.wm.current_output()?;
        let wanted = self.settings.value.common.system.appearance.zoom();
        let zoom = fitting(wanted, need, size);
        Some((output, size.map(|side| side / zoom), zoom))
    }

    /// The size that the renderer gave a text node, in the units of a sheet
    /// that shows `zoom` times its own size.
    pub(super) fn measured(&mut self, id: &str, zoom: f64) -> Option<[f64; 2]> {
        let nodes = self.query(&format!("id:{id}")).ok()?;
        let rect = nodes
            .first()
            .and_then(|n| n["rects"].as_object())
            .and_then(|r| r.values().next())
            .and_then(Value::as_array);
        rect.and_then(|r| Some([r.get(2)?.as_f64()? / zoom, r.get(3)?.as_f64()? / zoom]))
    }

    /// Takes the chip away when its time is up.
    pub(super) fn end_chip(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        if self.chip_until.is_some_and(|at| now >= at) {
            self.chip_until = None;
            self.apply(vec![Command::Remove {
                id: keys::CHIP.into(),
                to: None,
            }])?;
        }
        Ok(())
    }

    /// Takes away the chip, the sheets and the strip that the core kept from
    /// a tiling which crashed: nothing would close them, and the next ones
    /// have the same names.
    pub(super) fn clear_kept(&mut self, kept: &[Value]) -> Result<(), ClientError> {
        let old = [keys::CHIP, keys::KEYS, CARD, STRIP]
            .into_iter()
            .filter(|id| kept.iter().any(|node| node["id"] == *id));
        let gone = old.map(|id| Command::Remove {
            id: id.into(),
            to: None,
        });
        self.apply(gone.collect())
    }

    /// Shows the key list when it is hidden, and hides it when it shows.
    pub(super) fn toggle_keys(&mut self) -> Result<(), ClientError> {
        if self.keys_open() {
            return self.hide_sheets();
        }
        self.hide_sheets()?;
        let lang = chora_kit::words::Language::of_session();
        let rows = keys::rows(&self.wm.config, lang);
        let need = keys::needs(keys::least(&rows));
        let Some((output, size, zoom)) = self.sheet_room(need) else {
            return Ok(());
        };
        let aside = self.beside_chat(need[0], size[0], zoom)?;
        let parent = format!("screen:{output}");
        let mut commands = keys::key_list(&parent, size, &rows, &self.colors, lang);
        keys::aside(&mut commands, aside);
        enlarge(&mut commands, keys::KEYS, zoom);
        if self.apply_report(commands)? {
            let mut fit = self.key_list_fit(size, zoom);
            keys::aside(&mut fit, aside);
            if !fit.is_empty() {
                self.apply(fit)?;
            }
        }
        self.raise_sheet(keys::KEYS)
    }

    /// How far the key list stands from the middle of its output, `full`
    /// wide in its units, so that it stands beside the open chat. Without
    /// the room `need` there the chat closes: it would lie over the list,
    /// or take the keyboard with it as it closes later.
    fn beside_chat(&mut self, need: f64, full: f64, zoom: f64) -> Result<f64, ClientError> {
        let Some(room) = self.wm.beside_panel() else {
            return Ok(0.0);
        };
        let [left, wide] = room.map(|side| side / zoom);
        if wide >= need.min(full) {
            return Ok(left - (full - wide) / 2.0);
        }
        let conn = &mut self.rt.conn;
        match conn.call_method::<Value>("assistant", "chat.hide", json!({})) {
            Ok(_) => self.clear_panel()?,
            Err(err) => crate::log::log_warn!("chora-tiling: chat.hide: {err}"),
        }
        Ok(0.0)
    }

    /// Shows the sheet that was drawn, with a fade, and gives it the
    /// keyboard.
    pub(super) fn raise_sheet(&mut self, id: &str) -> Result<(), ClientError> {
        let fade = self.wm.config.animates().then_some(dress::FADE);
        let shown = PropsUpdate {
            opacity: Some(1.0),
            ..PropsUpdate::default()
        };
        self.apply(vec![
            dress::change(id.into(), shown, fade),
            Command::FocusNode {
                node: Some(id.into()),
            },
        ])?;
        self.sheet_on = self.wm.current_output().unwrap_or_default().0;
        self.open.open(Surface::new(id, Kind::Sheet).modal());
        Ok(())
    }

    /// Draws the open sheet again in the colours and the words of now.
    pub(super) fn redraw_sheets(&mut self) -> Result<(), ClientError> {
        if self.keys_open() {
            self.toggle_keys()?;
            self.toggle_keys()?;
        }
        self.redraw_card()
    }

    /// Draws the open sheets and the buttons of the windows anew in another
    /// text size than that of the `old` settings of the system; another
    /// change only paints the card.
    pub(super) fn follow_size(
        &mut self,
        old: &chora_kit::system::System,
    ) -> Result<(), ClientError> {
        if old.appearance.percent() == self.wm.config.common.system.appearance.percent() {
            return self.paint_card();
        }
        self.relayout()?;
        let look = self.close_look();
        let buttons = (self.sent.values()).flat_map(|p| crate::closer::resize(p, &look));
        let buttons = buttons.collect();
        self.apply(buttons)?;
        self.redraw_sheets()
    }

    /// The updates that make the panel of the key list as wide as the
    /// longest word that the renderer drew; none when it reports nothing.
    /// The list shows `zoom` times its own size.
    pub(super) fn key_list_fit(&mut self, output: [f64; 2], zoom: f64) -> Vec<Command> {
        let rect = |node: &Value| {
            let r = node["rects"].as_object()?.values().next()?.as_array()?;
            let side = |i: usize| Some(r.get(i)?.as_f64()? / zoom);
            Some([side(0)?, side(1)?, side(2)?, side(3)?])
        };
        let Some(panel) = self
            .query(&format!("id:{}-panel", keys::KEYS))
            .ok()
            .and_then(|nodes| nodes.first().and_then(rect))
        else {
            return Vec::new();
        };
        let words = self.query("kind:text").unwrap_or_default();
        let right = words
            .iter()
            .filter(|n| n["id"].as_str().is_some_and(keys::sets_width))
            .filter_map(rect)
            .map(|r| r[0] + r[2] - panel[0])
            .fold(0.0, f64::max);
        if right <= 0.0 {
            return Vec::new();
        }
        keys::fit_list(output, panel[3], right)
    }

    /// Whether the key list shows, and holds the keyboard.
    pub(super) fn keys_open(&self) -> bool {
        self.open.contains(keys::KEYS)
    }

    /// Whether the key list or the shared settings show, and hold the
    /// keyboard.
    pub(super) fn sheet_open(&self) -> bool {
        self.keys_open() || self.card_open()
    }

    /// Hides the key list and the shared settings and gives the keyboard
    /// back: to the focused window, or to the desktop of tiling when it
    /// held the keyboard before (D119). Does nothing when none shows. So
    /// does a window or another look that takes the keyboard.
    pub(super) fn hide_sheets(&mut self) -> Result<(), ClientError> {
        self.card = None;
        for id in [keys::KEYS, CARD] {
            if self.open.shut(id).is_none() {
                continue;
            }
            let back = (self.focus.node())
                .filter(|n| *n == crate::NAME)
                .map(String::from);
            self.apply(vec![
                Command::FocusNode { node: back },
                Command::Remove {
                    id: id.into(),
                    to: None,
                },
            ])?;
        }
        Ok(())
    }

    /// A press beside a sheet or a picker closes it and goes on to the
    /// window under it, which takes the keyboard as from any click. The
    /// `point` is that of the output with the clear area `node`.
    pub(super) fn press_beside(&mut self, node: &str, [x, y]: [f64; 2]) -> Result<(), ClientError> {
        self.hide_sheets()?;
        let output = crate::picker::output_of(node).unwrap_or(&self.sheet_on);
        let Some(output) = self.wm.outputs.iter().find(|o| o.name == output) else {
            return Ok(());
        };
        let [left, top, ..] = output.full.map(f64::from);
        let Some(under) = self.window_at([left + x, top + y]) else {
            return Ok(());
        };
        self.wm.focus(&under);
        self.focus.take();
        self.relayout()
    }
}

/// Whether a node is the clear area beside a sheet of tiling or a picker of
/// its bar.
pub(crate) fn is_beside(node: &str) -> bool {
    let sheet = [keys::KEYS, CARD]
        .iter()
        .any(|id| node.strip_prefix(id) == Some("-scrim"));
    sheet || node.starts_with(crate::picker::SCRIM)
}

#[cfg(test)]
mod tests;
