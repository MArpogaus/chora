//! Voice glue: the questions of the voice agent, which hide the hints,
//! the tick of the hints, and the titles of the panes. The HUD host
//! draws the voice HUD and the questions.

use super::{ClientError, Construct, Value};

impl Construct {
    /// An event `voice.KIND` of the voice agent: an open question hides
    /// the hints.
    pub(crate) fn follow(&mut self, event: &str, data: &Value) -> Result<(), ClientError> {
        if event == "voice.confirm" {
            self.asked = data["done"] != true && data.get("prompt").is_some();
            return self.hints_follow_the_question();
        }
        Ok(())
    }

    /// The voice agent went with its question open: nobody answers it any
    /// more, and the hints come back.
    pub(crate) fn question_ends(&mut self) -> Result<(), ClientError> {
        self.asked = false;
        self.hints_follow_the_question()
    }

    fn hints_follow_the_question(&mut self) -> Result<(), ClientError> {
        self.draw_hints()?;
        let names = self.label_commands();
        self.rt.conn.apply(names)
    }

    /// Whether the elements of the construct show.
    pub(crate) fn shows_hud(&self) -> bool {
        self.active && self.output.is_some()
    }

    /// The hints and the name under a resting pointer, at each turn of the
    /// loop.
    pub(crate) fn tick(&mut self) -> Result<(), ClientError> {
        self.name_the_rested()?;
        self.draw_hints()
    }

    /// The label text of a pane: the title of its window, or what
    /// `names::pane_label` makes of a window without one; the title of a
    /// note, the display name of a window manager, and the name of any
    /// other pane.
    pub(crate) fn pane_title(&mut self, k: usize) -> String {
        let pane = &self.panes[k];
        if let crate::Content::Note { title, .. } = &pane.content {
            return title.clone();
        }
        let name = pane.name.clone();
        let fallback = match &pane.content {
            crate::Content::Manager { manager } => crate::names::manager_name(manager),
            _ => name.clone(),
        };
        let Some(surface) = pane.window().map(str::to_owned) else {
            return fallback;
        };
        let command = match &pane.content {
            crate::Content::Window { command } => command.clone(),
            _ => None,
        };
        let label = self.window_label(&surface, &name, command.as_deref());
        if label.is_empty() { fallback } else { label }
    }

    /// The label of the window `surface`, `name` in the space, that was
    /// started with `command`, from what the core knows of it now.
    pub(crate) fn window_label(
        &mut self,
        surface: &str,
        name: &str,
        command: Option<&str>,
    ) -> String {
        let info = (self.rt.conn.query(&format!("id:{surface}")).ok())
            .and_then(|nodes| nodes.into_iter().next()?.surface)
            .unwrap_or_default();
        let label = crate::names::pane_label(
            (info.title.as_deref(), info.app_id.as_deref()),
            (command, &self.settings.value.terminal()),
            chora_kit::words::Language::of_session(),
        );
        if info.title.is_some_and(|title| title.trim() == label) {
            return label;
        }
        crate::names::numbered(label, name)
    }
}
