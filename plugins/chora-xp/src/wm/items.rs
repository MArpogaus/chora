//! The context menus of the entries of the start menu, and what the rows of
//! theirs and of the menus of the desktop icons do.

use chora_scene::Command;

use super::{Target, Wm, screen};
use crate::{
    context::{self, Item},
    startmenu::Menu,
};

impl Wm {
    /// The menu of the start menu entry under the pointer; `None` when the
    /// node is no entry.
    pub(super) fn open_item_menu(&mut self, node: &str, point: [i32; 2]) -> Option<Vec<Command>> {
        if !Menu::owns(node) {
            return None;
        }
        let item = self.menu.item(node, &mut self.icons)?;
        let kind = context::Target::Program(item.program.is_some());
        let mut commands = self.menu.hold(&mut self.theme, Some(node));
        let area = screen::area(self.screens.near(point));
        let menu = context::Menu::new(&self.theme, context::item(kind), point, area, 0);
        commands.extend(self.show_context(menu, area));
        self.item = Some(Target::Start(item));
        Some(commands)
    }

    /// Does what a row of the menu of an icon or an entry says.
    pub(super) fn act_item(&mut self, act: Item) -> Vec<Command> {
        match self.item.take() {
            Some(Target::Start(item)) => {
                let output = self.menu.output().map(String::from);
                let mut commands = self.close_menu();
                match act {
                    Item::Open => {
                        commands.extend(self.run(&item.action, output.as_deref()));
                    }
                    Item::Remove => {
                        let mut programs = self.settings.value.programs.clone();
                        if let Some(i) = item.program.filter(|&i| i < programs.len()) {
                            programs.remove(i);
                            commands
                                .extend(self.change(serde_json::json!({ "programs": programs })));
                        }
                    }
                }
                commands
            }
            Some(Target::Icon(key)) => match act {
                Item::Open => {
                    let token = self.rt.conn.activation_token();
                    self.open_icon(&key, token)
                }
                Item::Remove => Vec::new(),
            },
            None => Vec::new(),
        }
    }
}
