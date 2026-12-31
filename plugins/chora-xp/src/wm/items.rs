//! What the rows of the context menus do that belong to an entry of the
//! start menu or to a desktop icon.

use chora_scene::Command;

use super::{Target, Wm};
use crate::context::Item;

impl Wm {
    /// Does what a row of the menu of an icon or an entry says.
    pub(super) fn act_item(&mut self, act: Item) -> Vec<Command> {
        match self.item.take() {
            Some(Target::Start(item)) => {
                let output = self.menu_output().map(String::from);
                let mut commands = self.close_menu();
                match act {
                    Item::Open => {
                        let token = self.rt.conn.activation_token();
                        commands.extend(self.run_named(
                            &item.action,
                            Some(item.title),
                            token,
                            output.as_deref(),
                        ));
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
