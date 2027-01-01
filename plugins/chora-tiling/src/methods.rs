//! The methods tiling exports to other clients, as `methods.list` answers them.

use crate::{Action, Tiling, config::Own, layout::Layout};
use chora_kit::{give, runtime};
use chora_scene::ipc::{ExportMethod, RpcError};

use serde::Serialize;
use serde_json::{Value, json};

/// The answer of `tiling.set_layout` and `tiling.get_layout`.
#[derive(Serialize)]
struct LayoutInfo {
    layout: Layout,
    /// The gap of the old look, as `set_layout` sets it.
    gap: u16,
    /// The gap to the edge of the work area that the tiles have.
    gap_outer: i32,
    /// The gap between two tiles that they have.
    gap_inner: i32,
    master_width: f64,
    masters: usize,
    columns: usize,
    /// The windows that show on the current output, in their order.
    windows: Vec<String>,
    /// How many windows of the current tags are minimized.
    minimized: usize,
    keys: BarKeys,
}

/// The keys that the tooltip of the layout word names, spelled as in the
/// key list; none for an action without a key.
#[derive(Serialize)]
struct BarKeys {
    next_layout: Option<String>,
    restore_minimized: Option<String>,
}

impl Tiling {
    /// The answer of `get_layout` about an output, the current one if none
    /// has the name.
    pub(super) fn layout_on(&mut self, output: Option<&str>) -> Result<Value, RpcError> {
        let current = self.wm.current_output().map(|(name, _)| name);
        self.wm.press_output(output.unwrap_or_default());
        let answer = self.layout_info();
        self.wm.press_output(&current.unwrap_or_default());
        answer
    }

    /// The answer of `set_layout` and `get_layout`.
    pub(super) fn layout_info(&self) -> Result<Value, RpcError> {
        let (layout, params) = self
            .wm
            .current()
            .ok_or_else(|| RpcError::rejected("no output"))?;
        let (gap_outer, gap_inner) = self.wm.config.gaps();
        let info = LayoutInfo {
            layout,
            gap: self.wm.config.gap,
            gap_outer,
            gap_inner,
            master_width: params.master_width,
            masters: params.masters,
            columns: params.columns,
            windows: self.wm.shown_windows(),
            minimized: self.wm.minimized(),
            keys: BarKeys {
                next_layout: self.key_of(&Own::NextLayout),
                restore_minimized: self.key_of(&Own::RestoreMinimized),
            },
        };
        #[allow(clippy::expect_used, reason = "a layout has string keys only")]
        let value = serde_json::to_value(info).expect("layouts always serialize");
        Ok(value)
    }

    /// The first key of an action of tiling, spelled as in the key list.
    pub(super) fn key_of(&self, own: &Own) -> Option<String> {
        (self.wm.config.common.bindings.iter())
            .find(|(_, action)| matches!(action, Action::Look(bound) if bound == own))
            .map(|(key, _)| {
                chora_kit::keysheet::chord(&key.replace("MOD", &self.wm.config.modifier))
            })
    }
}

/// The layout values that `set_layout` accepts.
pub(super) fn layout_schema() -> Value {
    json!({
        "enum": [
            "tile", "tile_left", "tile_bottom", "tile_top", "fair",
            "fair_horizontal", "spiral", "dwindle", "max", "fullscreen",
            "magnifier", "floating",
        ],
        "description": "The layout of the current tag.",
    })
}

/// The methods that other clients call, with description and schema of
/// their parameters, as `methods.list` answers them.
pub(super) fn exported_methods() -> Vec<ExportMethod> {
    let mut methods = layout_methods();
    methods.extend(window_methods());
    methods.extend(chora_kit::screencast::methods());
    methods.push(chora_kit::clock::method());
    methods
}

/// The methods about layouts, tags and the key list.
pub(super) fn layout_methods() -> Vec<ExportMethod> {
    let field = |ty: &str, description: &str| json!({"type": ty, "description": description});
    vec![
        runtime::method(
            "set_layout",
            "Sets the layout and the gap of the current tag.",
            json!({
                "layout": layout_schema(),
                "gap": field("integer", "The gap in logical pixels."),
            }),
            &[],
        ),
        runtime::method(
            "show_keys",
            "Shows the list of all keys, or hides it, as the binding does.",
            json!({}),
            &[],
        ),
        runtime::method(
            "show_settings",
            "Shows the settings of every view (light or dark, sound, clock, motion), or hides them, as the binding does. With `row` they show with that row chosen, also when they show already.",
            json!({"row": {"enum": chora_kit::rows::Row::ALL.map(chora_kit::rows::Row::id),
                "description": "The row that the arrows change."}}),
            &[],
        ),
        runtime::privileged(
            ["Shall I open the chat?", "Soll ich den Chat öffnen?"],
            runtime::method(
                "show_helper",
                "Opens the chat with the helper, as MOD+a does: the click on the helper word of the bar calls it, so that the field gets the keyboard.",
                json!({}),
                &[],
            ),
        ),
        runtime::method(
            "hide_keys",
            "Hides the list of all keys when it shows; nothing otherwise. The launcher and the power menu call it before they open.",
            json!({}),
            &[],
        ),
        runtime::method(
            "next_layout",
            "Goes to the next layout of the current tag, as the binding does.",
            json!({}),
            &[],
        ),
        runtime::method(
            "get_layout",
            "Answers the layout of the current tag.",
            json!({"output": field("string", "The output; the current one by default.")}),
            &[],
        ),
        runtime::method(
            "get_tags",
            "Answers the tags of each output: shown, focused, occupied and urgent.",
            json!({}),
            &[],
        ),
        give::method(),
        runtime::state_method(),
    ]
}

/// The methods about tags and windows.
pub(super) fn window_methods() -> Vec<ExportMethod> {
    let field = |ty: &str, description: &str| json!({"type": ty, "description": description});
    let window = || field("string", "The surface id of the window.");
    let tag = || field("integer", "The tag number, from 1.");
    let on_surface = json!({"surface": window()});
    vec![
        runtime::method(
            chora_kit::launcher::STARTS_HERE,
            "The window that comes with this activation token opens on the tag that shows now. The program list calls it before it starts a program.",
            json!({"token": field("string", "The activation token of the start.")}),
            &["token"],
        ),
        runtime::method(
            "view_tag",
            "Shows a tag on the current output.",
            json!({"tag": tag()}),
            &["tag"],
        ),
        runtime::method(
            "move_to_tag",
            "Moves a window to a tag.",
            json!({"surface": window(), "tag": tag()}),
            &["surface", "tag"],
        ),
        runtime::method(
            "focus",
            "Focuses a window.",
            on_surface.clone(),
            &["surface"],
        ),
        runtime::method("focus_next", "Focuses the next window.", json!({}), &[]),
        runtime::method("focus_prev", "Focuses the previous window.", json!({}), &[]),
        runtime::method(
            "restore_minimized",
            "Shows the window again that was minimized last, as the binding does; nothing when none is.",
            json!({"output": field("string", "The output; the current one by default.")}),
            &[],
        ),
        chora_kit::switch::method(),
        runtime::method(
            "swap_master",
            "Swaps a window into the master slot.",
            on_surface,
            &["surface"],
        ),
    ]
}

#[cfg(test)]
mod tests;
