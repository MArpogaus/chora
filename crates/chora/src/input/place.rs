//! The rule of key grabs between window managers: where the person is
//! when a key goes down, and which grabs wait for that place. The safety
//! layer (D23) is decided before this rule and stays above every plugin.

use super::{KeyAction, State};

use smithay::{
    input::keyboard::{Keysym, ModifiersState},
    utils::{Logical, Point},
};

/// The chord of a pressed key as the bindings name it: the modifiers and
/// the keysym without Shift. Where the layout has a symbol only with
/// Shift, as the slash on a German keyboard, the chord is the symbol
/// without Shift when a client binds it, and none binds the key with
/// Shift. A letter needs its Shift, and a swallow is no binding.
pub(super) fn chord(
    state: &State,
    mods: &ModifiersState,
    (syms, modified): (&[Keysym], &[Keysym]),
) -> (ModifiersState, Vec<Keysym>) {
    let symbol =
        |sym: &&Keysym| !syms.contains(sym) && sym.key_char().is_some_and(|c| !c.is_alphabetic());
    let plain = ModifiersState {
        shift: false,
        ..*mods
    };
    let symbols: Vec<Keysym> = modified.iter().filter(symbol).copied().collect();
    if mods.shift && !state.ipc.binds(mods, syms) && state.ipc.binds(&plain, &symbols) {
        return (plain, symbols);
    }
    (*mods, syms.to_vec())
}

/// The grab of a binding, unless the session is locked. A grab that waits
/// for the manager of another place swallows the key: it must not reach
/// the focused client as a raw key (sh-24). The grabs of the owner of the
/// keyboard focus never wait: its keys are the ones of the person, wherever
/// a chord of another manager took the place. An injected key follows the
/// same place, the keyboard of the person, but never the pointer, which
/// an injection moves too: without a keyboard place it goes to the grab.
/// The test mode of `injected_press_is_real` counts an injected button
/// press as an act of the person; it never makes an injected key follow
/// the pointer.
pub(super) fn grab_action(
    state: &State,
    mods: &ModifiersState,
    syms: &[Keysym],
    injected: bool,
) -> Option<KeyAction> {
    if state.lock.is_some() {
        return None;
    }
    let find = |allowed: &dyn Fn(u64) -> bool| {
        let grab = state.ipc.grab_for_where(mods, syms, allowed);
        grab.or_else(|| state.ipc.swallow_for(mods, syms, allowed))
    };
    find(&|_| true)?;
    let by_pointer = !injected;
    let place = key_place(state, by_pointer);
    let keyboard = focus_owner(state);
    let held_back = |conn| {
        place.as_deref().is_some_and(|place| {
            holds_other_claim(state, conn, place)
                && keyboard.is_none_or(|owner| state.ipc.name(conn) != Some(owner))
        })
    };
    let Some((conn, binding)) = find(&|c| !held_back(c)) else {
        return Some(KeyAction::Swallow);
    };
    let give_key = state.ipc.is_anywhere(conn, &binding);
    if !give_key && the_walk_of_another_look_has_the_key(state, conn, place.as_deref()) {
        return None;
    }
    Some(KeyAction::Grab(conn, binding, injected))
}

/// Whether the key is one of the walk of the look where the person is, not
/// of the window manager `holder` that grabbed it for its own screen: the
/// keyboard is with a node of the look at `place` (the walk of the
/// construct), both manage screens that do not overlap, and the grab is no
/// give key (the flag `anywhere`), which carries a window from any look.
/// The caller checks that. The key then goes to the node as a key
/// of the walk, as it does with no other look beside (co-93).
fn the_walk_of_another_look_has_the_key(state: &State, holder: u64, place: Option<&str>) -> bool {
    let Some(place) = place else {
        return false;
    };
    let Some(holder) = state.ipc.name(holder).filter(|name| *name != place) else {
        return false;
    };
    state.scene.focused_node_owner() == Some(place)
        && state.ipc.live(place)
        && !manages_only_virtual_outputs(state, place)
        && !manages_only_virtual_outputs(state, holder)
        && !claims_overlap(state, place, holder)
}

/// Whether a claim of `a` and a claim of `b` share a point: two looks on
/// one screen, which take the keys of that screen together.
fn claims_overlap(state: &State, a: &str, b: &str) -> bool {
    let claims = |name: &str| -> Vec<[f64; 4]> {
        (state.scene.nodes())
            .filter(|n| n.owner.as_deref() == Some(name))
            .filter_map(|n| n.props.claim)
            .collect()
    };
    let others = claims(b);
    claims(a).iter().any(|[x, y, w, h]| {
        others.iter().any(|[ox, oy, ow, oh]| {
            x < &(ox + ow) && ox < &(x + w) && y < &(oy + oh) && oy < &(y + h)
        })
    })
}

/// The window manager where the person is when a key goes down: the one
/// that a click on its empty claim chose (D55), else the owner of the
/// keyboard focus, of a node or of a window (no window while a clicked
/// layer surface has the keyboard), else, `by_pointer`, the one whose
/// claim holds the pointer. The keyboard goes before the pointer, which
/// may rest on any pane while the person types.
fn key_place(state: &State, by_pointer: bool) -> Option<String> {
    if let Some(chosen) = state.chosen_manager() {
        return Some(chosen.into());
    }
    if let Some(owner) = focus_owner(state) {
        return Some(owner.into());
    }
    if !by_pointer {
        return None;
    }
    let spot = state.spot(state.pointer_layout)?;
    let point = [spot.scene.x, spot.scene.y];
    chora_scene::claimant_at(state.scene.nodes(), point, |n| state.ipc.live(n)).map(String::from)
}

/// The live window manager with a claim that owns the keyboard focus, of a
/// node or of a window (no window while a clicked layer surface has the
/// keyboard).
fn focus_owner(state: &State) -> Option<&str> {
    let scene = &state.scene;
    let window_owner = || {
        let surface = state
            .focused_surface()
            .filter(|_| !state.layer_has_keyboard())?;
        scene.node(surface)?.owner.as_deref()
    };
    (scene.focused_node_owner())
        .or_else(window_owner)
        .filter(|owner| state.ipc.live(owner) && scene.holds_claim(owner))
}

/// Whether the client of `conn` is a window manager of virtual outputs,
/// other than `place`, where the person is: its claims all lie on
/// virtual outputs, as those of a manager in a pane or on a face of a
/// cube do. A space that shows them on a screen is no such manager, and
/// keeps its keys.
pub(crate) fn holds_other_claim(state: &State, conn: u64, place: &str) -> bool {
    let Some(name) = state.ipc.name(conn).filter(|name| *name != place) else {
        return false;
    };
    manages_only_virtual_outputs(state, name)
}

/// Whether the claims of the client `name` all lie on virtual outputs.
fn manages_only_virtual_outputs(state: &State, name: &str) -> bool {
    let virtuals: Vec<_> = (state.assets.virtuals.iter())
        .map(|v| crate::output::output_area(v.output()).to_f64())
        .collect();
    let mut claims = (state.scene.nodes())
        .filter(|n| n.owner.as_deref() == Some(name))
        .filter_map(|n| n.props.claim)
        .peekable();
    claims.peek().is_some()
        && claims.all(|[x, y, _, _]| {
            virtuals
                .iter()
                .any(|area| area.contains(Point::<f64, Logical>::from((x, y))))
        })
}
