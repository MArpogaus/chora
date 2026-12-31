//! The text size of the person on what xp draws itself. The taskbar, the
//! menus, the dialogs and the icons are laid out in units of that size,
//! and their groups show them larger; a window of a program keeps its
//! pixels.

use super::{Command, MENUS, PropsUpdate, Rect, Wm, launch, taskbar};
use chora_kit::zoom;
use chora_scene::{OutputInfo, Transform};

impl Wm {
    /// How many times its own size xp shows what it draws.
    pub(super) fn zoom(&self) -> f64 {
        self.settings.value.common.system.appearance.zoom()
    }

    /// A box of the scene in the units of what xp draws.
    pub(super) fn units(&self, rect: Rect) -> Rect {
        zoom::around(rect, self.zoom())
    }

    /// A point of the scene in the units of what xp draws.
    pub(super) fn unit([x, y]: [i32; 2], zoom: f64) -> [i32; 2] {
        [zoom::units(x, zoom), zoom::units(y, zoom)]
    }

    /// The scale of the pictures: they are sharp on the output with the
    /// largest scale, in the text size of the person.
    pub(super) fn picture_scale(&self, outputs: &[OutputInfo]) -> f64 {
        super::max_scale(outputs) * self.zoom()
    }

    /// The file of the Run box: the one of the flavor, or a copy of it in
    /// the text size of the person.
    pub(super) fn run_box_file(&self) -> std::path::PathBuf {
        let file = self.theme.path("fuzzel.ini");
        if self.zoom() <= 1.0 {
            return file;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            return file;
        };
        let sized = launch::sized(&text, self.zoom());
        (self.theme.cache_file("fuzzel.ini", &sized)).unwrap_or(file)
    }

    /// The pixels that the taskbar takes from the windows of a work area.
    pub(super) fn bar_edge(&self, area: Rect) -> i32 {
        taskbar::covered(area, taskbar::edge(self.taskbar), self.zoom())
    }

    /// The menus in the text size of the person.
    pub(super) fn sized_menus(&self) -> Command {
        let zoom = self.zoom();
        Command::Update {
            id: MENUS.into(),
            props: PropsUpdate {
                transform: Some(Transform::scale(zoom, zoom, 1.0)),
                ..PropsUpdate::default()
            },
        }
    }

    /// The text size in whole percent, for the captions of the windows.
    pub(super) fn percent(&self) -> i32 {
        i32::from(self.settings.value.common.system.appearance.percent())
    }

    /// Gives the windows their captions in a new text size, once the
    /// screens know the room above the taskbar: a client keeps its size,
    /// but for a frame that would leave the screen or that fills it.
    pub(super) fn grow_captions(&mut self) -> Vec<Command> {
        let percent = self.percent();
        let mut commands = Vec::new();
        for window in &mut self.windows {
            window.percent = percent;
            let active = self.focused.as_deref() == Some(window.surface.as_str());
            commands.extend(window.style(&mut self.theme, active));
        }
        for output in self.screens.names() {
            let area = super::screen::usable(self.screens.named(&output));
            let windows = self.windows_on(&output);
            commands.extend(self.keep_inside(&windows, area));
        }
        commands
    }

    /// Shows what is open in a new text size: the dialogs grow where they
    /// stand, a menu closes.
    pub(super) fn follow_size(&mut self) -> Vec<Command> {
        let zoom = self.zoom();
        if (zoom - self.sized).abs() < f64::EPSILON {
            return Vec::new();
        }
        self.sized = zoom;
        let percent = self.settings.value.common.system.appearance.percent();
        let mut commands = self.rescale().unwrap_or_else(|err| {
            crate::log::log_warn!("the text size: {err}");
            Vec::new()
        });
        commands.push(self.sized_menus());
        commands.extend(self.close_context());
        for i in 0..self.panels.len() {
            let frame = self.panels[i].window_ref().frame();
            let [x, y, w, h] = super::screen::area(self.screens.at(frame));
            let area = [x, y, w, h - self.bar_edge([x, y, w, h])];
            let window = self.panels[i].window();
            window.grow(zoom, area);
            commands.push(window.place());
            if let Some(display) = self.panels[i].display() {
                display.set_text(percent);
            }
            commands.extend(self.redraw_panel(i));
        }
        commands
    }
}
