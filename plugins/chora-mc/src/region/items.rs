//! What each region shows: the items of its contents and the plan of a
//! scene, built from the settings and the state of the helper.

use super::{
    BTreeMap, Content, Kind, Look, Mc, PropsUpdate, Region, Scene, System, Type, fit, title_of,
};
use chora_kit::zoom;

/// Where the words of a row of the full key list begin, so that
/// `Super+Shift+Escape` fits before them.
pub(crate) const FULL_LIST_WORDS: f64 = 152.0;
/// The lines of the grid on an output that shows the settings below the
/// other contents of their side.
const SETTINGS_LINES: f64 = 24.0;
/// The least height of a line of the full key list, in its letters.
const LEAST_LINE: f64 = 1.3;
/// The lines of the grid over the full key list: the edge, the state line,
/// and the free line after it.
const LIST_TOP: f64 = 3.0;
/// The doors of the column in the order of their keys: Up and Down move along
/// them (mc-68).
pub const DOORS: [&str; 6] = [
    "programs",
    "lock",
    "power",
    "screenshot",
    "settings",
    "volume",
];
/// How many doors stand in a line.
const DOORS_PER_LINE: usize = 3;
/// The space from one door of a line to the next, in pixels.
const DOOR_STEP: f64 = 100.0;

/// The content that names the next entry of the day in the footer.
const NEXT: &str = "next";

/// The content that names the previous page in the footer.
const PREV: &str = "prev";

/// The content that closes the window of the page, in the footer.
const CLOSE_WINDOW: &str = "close";

/// The content that brings the hidden margin column back, in the footer.
const COLUMN: &str = "column";

/// One text node of a region.
pub struct Item {
    pub id: String,
    pub slot: i32,
    /// The props, without the place.
    pub props: PropsUpdate,
    /// Where a stack in a side puts space before it: a new content.
    pub first: bool,
    /// The place across a side, from its left edge.
    pub x: f64,
    pub put: Put,
    /// Space before the item in a stack, in pixels.
    pub before: f64,
    /// The width at the right end of its line that a text put there
    /// ([`Put::End`]) takes: the item wraps before it.
    pub end: f64,
    /// What a click on it does: a binding as `key:Super+n`, a helper as
    /// `agent:NAME`; it also shows the focus mark under the pointer.
    pub hit: Option<String>,
    /// A close mark stands before the text: two bars, drawn, not a glyph.
    pub mark: bool,
    /// The item gives way when its side is too full, the last first.
    pub shed: bool,
    /// A track stands in the line of the item, with no text of its own.
    pub bar: Option<crate::level::Bar>,
    /// The height of its line, as a part of a line of the grid: 1, or less
    /// in a list that is set smaller to fit, which leaves the grid.
    pub line: f64,
}

/// Where an item of a side stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Put {
    /// One under the other from the top.
    Stack,
    /// At the foot of the side, above its lower edge.
    Foot,
    /// At the foot, with a hairline over the width of the side above it.
    FootRule,
    /// At the foot, in the line of the item before it.
    FootRow,
    /// At the foot, the first of a line whose items take the pointer by
    /// their own width.
    FootStart,
    /// In the line of the item before it, at `x`.
    Row,
    /// In the line of the item before it, flush right.
    End,
    /// In the line of the item before it, right after it.
    After,
    /// Where the box of the chat begins: it runs to the foot of the side.
    Slot,
}

impl Put {
    pub(super) fn foot(self) -> bool {
        matches!(
            self,
            Self::Foot | Self::FootRule | Self::FootRow | Self::FootStart
        )
    }

    pub(super) fn own_width(self) -> bool {
        matches!(
            self,
            Self::End | Self::After | Self::Row | Self::FootRow | Self::FootStart
        )
    }

    pub(super) fn at_left(self) -> bool {
        matches!(self, Self::End | Self::After)
    }

    pub(super) fn row(self) -> bool {
        matches!(self, Self::FootRow | Self::Row | Self::End | Self::After)
    }
}

impl Item {
    /// A text item that stacks in a side.
    pub fn text(id: String, slot: i32, props: PropsUpdate, first: bool) -> Self {
        Self {
            id,
            slot,
            props,
            first,
            x: 0.0,
            put: Put::Stack,
            before: 0.0,
            end: 0.0,
            hit: None,
            mark: false,
            shed: false,
            bar: None,
            line: 1.0,
        }
    }
}

/// The items and the docked app of each region.
pub type Plan = BTreeMap<Region, (Vec<Item>, Option<String>)>;

/// The time and the words of a note, `18:51  Update ready`.
fn split_time(line: &str) -> Option<(&str, &str)> {
    let (time, words) = line.split_once("  ")?;
    let digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
    let (hour, minute) = time.split_once(':')?;
    (digits(hour) && digits(minute)).then_some((time, words.trim_start()))
}

impl Mc {
    /// The type of a content: its own style on the base of its kind. The
    /// state of the agent shows in the accent, as long as no style says
    /// otherwise.
    pub fn content_type(&self, content: &Content, title: bool) -> Type {
        let base = match content.kind {
            _ if title => "label",
            Kind::Head | Kind::Clock => "running_head",
            Kind::Hud | Kind::Agents => "hud",
            Kind::Chat => "body",
            Kind::State
            | Kind::Text
            | Kind::App
            | Kind::Keys
            | Kind::Doors
            | Kind::Screencast
            | Kind::Notices => "margin",
        };
        let style = content.style.as_ref().filter(|_| !title);
        let mut ty = self.ty(base, style);
        if content.kind == Kind::State && style.is_none_or(|s| s.color.is_none()) {
            ty.color = (self.settings.value.colors())
                .get("accent")
                .copied()
                .unwrap_or(ty.color);
        }
        ty
    }

    /// The title and the text of a content now in a scene; an empty text
    /// hides it.
    pub(super) fn content_text(
        &self,
        name: &str,
        content: &Content,
        scene: &str,
    ) -> (String, String) {
        match content.kind {
            Kind::Head => (String::new(), self.head(scene)),
            Kind::Clock => (
                String::new(),
                self.clocks.get(name).cloned().unwrap_or_default(),
            ),
            Kind::State => (String::new(), self.hud.state.clone()),
            Kind::Hud => (String::new(), self.hud.text.clone()),
            Kind::Agents => (String::new(), self.agent_line().join("  ")),
            Kind::Text => self
                .texts
                .get(name)
                .map(|(title, lines)| (title.clone(), lines.join("\n")))
                .unwrap_or_default(),
            Kind::App
            | Kind::Keys
            | Kind::Chat
            | Kind::Doors
            | Kind::Screencast
            | Kind::Notices => (String::new(), String::new()),
        }
    }

    /// The running head of a scene: its number, and the one of its chapter
    /// or its title.
    pub(super) fn head(&self, name: &str) -> String {
        let Some(scene) = self.scenes.get(name) else {
            return String::new();
        };
        let chapter = &scene.chapter;
        let words = (chapter.running_head.clone())
            .or_else(|| chapter.title.clone())
            .unwrap_or_else(|| title_of(name));
        format!("{}  {words}", self.number(name))
    }

    /// Whether a region shows in a scene: as the toggle says, else as the
    /// scene says, else as the settings say. The window of a program
    /// fills the text block of its page, so that the column shows beside
    /// it as beside any page, and its doors stay on the screen (mc-42).
    pub(crate) fn shown(&self, region: Region, name: &str) -> bool {
        let scene = self.scenes.get(name);
        let side = matches!(region, Region::Left | Region::Right);
        if side && self.asked.is_some() && self.holds_chat(region, name) {
            return true;
        }
        self.toggled
            .get(&region)
            .or_else(|| scene.and_then(|s: &Scene| s.regions.get(&region)))
            .copied()
            .unwrap_or_else(|| {
                let config = &self.settings.value;
                let preset = config.presets.get(&config.preset);
                let shown = (preset.and_then(|p| p.shown.get(&region)).copied())
                    .unwrap_or(config.regions.get(region).shown);
                shown && !(side && scene.is_none())
            })
    }

    /// Whether a person hid the margin column of a scene.
    fn column_is_hidden(&self, name: &str) -> bool {
        self.toggled.get(&Region::Right) == Some(&false) && !self.shown(Region::Right, name)
    }

    /// Whether a side holds the chat, and so the card of a question.
    fn holds_chat(&self, region: Region, name: &str) -> bool {
        let contents = &self.settings.value.contents;
        (self.placed(name).get(&region))
            .is_some_and(|slots| slots.iter().any(|(_, c)| contents[c].kind == Kind::Chat))
    }

    /// The binding of an action, as the key list names it.
    fn key_of(&self, action: &crate::config::Action) -> Option<String> {
        (self.settings.value.common.bindings.iter())
            .find(|(_, a)| *a == action)
            .map(|(key, _)| format!("key:{key}"))
    }

    /// The items of the regions of a scene, and the docked app of each.
    /// The list of all keys has its side to itself under the state line,
    /// so that it fits a small screen, and so have the settings in a large
    /// text size on an output of few lines; the other sides keep their content.
    /// The card of a question takes the place of the chat, the notices and
    /// the keys; the task card stays, since its door may have led to the
    /// question. The sides show only where they fit.
    pub fn items(&self, name: &str) -> Plan {
        let contents = &self.settings.value.contents;
        let mut out = Plan::new();
        for (region, slots) in self.placed(name) {
            let dock = (slots.iter().map(|(_, c)| c))
                .find(|c| contents[*c].kind == Kind::App && self.docks.contains_key(*c))
                .cloned();
            let keys = |c: &String| contents[c].kind == Kind::Keys;
            let alone = self.keys == crate::keys::List::All || self.settings_need_the_side();
            let whole = alone && slots.iter().any(|(_, c)| keys(c));
            let asked = self.asked.is_some() && !self.chat.open && self.holds_chat(region, name);
            let stays = |c: &String| {
                let kind = contents[c].kind;
                if asked {
                    return !matches!(kind, Kind::Notices | Kind::Keys);
                }
                !whole || matches!(kind, Kind::State | Kind::Keys | Kind::Doors)
            };
            let items: Vec<Item> = (slots.iter())
                .filter(|(_, c)| stays(c))
                .flat_map(|(slot, c)| self.content_items(region, *slot, c, name))
                .map(|item| Item {
                    x: item.x * self.settings.value.zoom(),
                    ..item
                })
                .collect();
            if !items.is_empty() || dock.is_some() {
                out.insert(region, (items, dock));
            }
        }
        let [left, right] = self.side_widths(name);
        out.retain(|region, _| match region {
            Region::Left => left > 0.0,
            Region::Right => right > 0.0,
            _ => true,
        });
        out
    }

    /// The text items of a content in a region: one in a line, else its
    /// title and its lines.
    fn content_items(&self, region: Region, slot: i32, name: &str, scene: &str) -> Vec<Item> {
        let content = &self.settings.value.contents[name];
        let side = !region.is_line();
        match content.kind {
            Kind::Agents => self.agent_items(region, slot, name, content),
            Kind::State if side => self.state_items(region, slot, (name, scene)),
            Kind::Chat if side => self.chat_items(slot, name, content, region),
            Kind::Keys if side => self.key_items(slot, name, content, region),
            Kind::Doors if side => self.door_items(slot, name, content, region),
            Kind::Screencast if side => self.screencast_items(slot, name, content, region),
            Kind::Notices if side => {
                let id = format!("{}-{name}", self.region_id(region));
                self.notice_items(slot, &id, content)
            }
            Kind::App
            | Kind::Chat
            | Kind::Keys
            | Kind::Doors
            | Kind::Screencast
            | Kind::Notices => Vec::new(),
            _ => self.text_items(region, slot, (name, scene)),
        }
    }

    /// The text of a content that has none of its own: a free line for the
    /// state word of the host, the line to the next page in the footer.
    fn filled(
        &self,
        region: Region,
        (name, scene): (&str, &str),
        text: &str,
    ) -> (String, Option<String>) {
        let content = &self.settings.value.contents[name];
        if !text.is_empty() {
            return (text.to_owned(), None);
        }
        if content.kind == Kind::State && !region.is_line() {
            return (" ".to_owned(), None);
        }
        if name == NEXT && region.is_line() {
            let line = self.next_page_line(scene).unwrap_or_default();
            return (line, self.key_of(&Look::NextScene.into()));
        }
        if name == PREV && region.is_line() {
            let line = self.previous_page_line(scene).unwrap_or_default();
            return (line, self.key_of(&Look::PreviousScene.into()));
        }
        if name == CLOSE_WINDOW && region.is_line() && self.windows.contains_key(scene) {
            let key = self.key_of(&crate::config::Action::System(System::Close));
            return ("Close window".to_owned(), key);
        }
        if name == COLUMN && region.is_line() && self.column_is_hidden(scene) {
            let key = self.key_of(&Look::Toggle(Region::Right).into());
            return ("Show column".to_owned(), key);
        }
        (String::new(), None)
    }

    /// The state line of a side: the state word that mc draws, if any,
    /// and the word for the microphone. Where the HUD host draws the
    /// state word at the right, the word for the microphone takes the
    /// free line at the left.
    fn state_items(&self, region: Region, slot: i32, (name, scene): (&str, &str)) -> Vec<Item> {
        let mut items = self.text_items(region, slot, (name, scene));
        let id = format!("{}-{name}", self.region_id(region));
        let blank = |item: &Item| {
            item.props
                .text
                .as_deref()
                .is_none_or(|t| t.trim().is_empty())
        };
        let alone = items.iter().all(blank);
        if let Some(word) = self.mic_item(&id, slot, alone) {
            if alone {
                items.clear();
            }
            items.push(word);
        }
        items
    }

    /// The token of the hit `node`, as its item names it. A hit of the
    /// set before the current one, which fades out and takes the pointer
    /// until it is gone, has the token of its item in the current set.
    pub(crate) fn hit_token(&self, node: &str) -> Option<String> {
        let base = node.strip_suffix("-hit")?;
        let main = [self.main_set(), self.main_set() ^ 1];
        let on_main = (main.iter()).any(|set| base.starts_with(&format!("mc-r{set}-")));
        let (page, set) = if on_main {
            (self.main_page(), self.main_set())
        } else {
            (self.current.as_ref(), self.set)
        };
        let before = format!("mc-r{}-", set ^ 1);
        let base = base
            .strip_prefix(&before)
            .map_or_else(|| base.to_owned(), |rest| format!("mc-r{set}-{rest}"));
        let name = page.cloned().unwrap_or_default();
        (self.items(&name).into_values())
            .flat_map(|(items, _)| items)
            .find(|i| i.id == base)
            .and_then(|i| i.hit)
    }

    /// A press on the word for the microphone; see [`Mc::press_mic`].
    pub fn click_mic(&mut self, node: &str, injected: bool) -> bool {
        (self.hit_token(node)).is_some_and(|token| self.press_mic(&token, injected))
    }

    fn text_items(&self, region: Region, slot: i32, (name, scene): (&str, &str)) -> Vec<Item> {
        let content = &self.settings.value.contents[name];
        let (title, text) = self.content_text(name, content, scene);
        let (mut text, hit) = self.filled(region, (name, scene), &text);
        let id = format!("{}-{name}", self.region_id(region));
        if content.folds && self.chat.open && !region.is_line() {
            return self.folded_items(slot, &id, content, (&title, &text));
        }
        let quiet = content.empty && text.is_empty() && !region.is_line();
        if quiet {
            text = crate::keys::nothing_new(chora_kit::words::Language::of_session()).into();
        }
        if content.folds && !region.is_line() && !quiet && !text.is_empty() {
            return self.note_items(slot, &id, content, (&title, &text));
        }
        let item = |id: String, is_title: bool, text: &str, first: bool| {
            let mut props = self.content_type(content, is_title).props(text);
            if quiet && !is_title {
                props.color = self.settings.value.colors().get("muted").copied();
            }
            Item {
                hit: hit.clone(),
                ..Item::text(id, slot, props, first)
            }
        };
        if region.is_line() {
            let text = text.replace('\n', "  ·  ");
            return (!text.is_empty())
                .then(|| item(id, false, &text, true))
                .into_iter()
                .collect();
        }
        let opened = self.toggled.get(&region) == Some(&true) && region != Region::Right;
        let mut items = Vec::new();
        if !title.is_empty() && (opened || !text.is_empty()) {
            items.push(item(format!("{id}-title"), true, &title, true));
        }
        if !text.is_empty() {
            let first = items.is_empty();
            items.push(item(id, false, &text, first));
        }
        items
    }

    /// The chat in a side: while it is closed a door, `Chat with a helper`
    /// and the key of the chat flush right, under a head with the state
    /// word of the helper; while it is open the head with `Esc  Close`, or
    /// `Close` while Escape goes to a program, and the place of the box of
    /// the host, whose header says so when no helper is set up. While a
    /// helper asks, its card has the place of the head and the door.
    fn chat_items(&self, slot: i32, name: &str, content: &Content, region: Region) -> Vec<Item> {
        let id = format!("{}-{name}", self.region_id(region));
        let margin = self.ty("margin", None);
        let open = self.chat.open;
        let place = Item {
            put: Put::Slot,
            ..Item::text(format!("{id}-slot"), slot, margin.props(" "), !open)
        };
        if self.asked.is_some() && !open {
            return vec![place];
        }
        let head = self.content_type(content, true).props("Chat");
        let mut items = vec![Item::text(format!("{id}-title"), slot, head, true)];
        let end = |part: &str, text: &str, hit: Option<&str>| Item {
            put: Put::End,
            hit: hit.map(str::to_owned),
            ..Item::text(format!("{id}-{part}"), slot, margin.props(text), false)
        };
        if open {
            let close = ["Close", "Esc  Close"][usize::from(self.keys_named())];
            items.push(Item {
                put: Put::End,
                ..end("close", close, Some("chat:close"))
            });
            items.extend(self.notices_line(slot, &id));
            items.push(place);
            return items;
        }
        items.push(end("state", &self.helper_state_word(), None));
        let language = chora_kit::words::Language::of_session();
        let chat = chora_kit::keysheet::words(&System::Chat, language).unwrap_or_default();
        let door = self
            .content_type(content, false)
            .props(&format!("{chat} ..."));
        items.push(Item {
            hit: Some("chat:open".into()),
            ..Item::text(format!("{id}-door"), slot, door, false)
        });
        let key = (self.settings.value.common.bindings.iter())
            .find(|(_, a)| **a == System::Chat.into())
            .map(|(k, _)| chora_kit::keysheet::chord(k));
        items.extend(key.map(|key| end("key", &key, None)));
        items
    }

    /// The state word of the helper door: the state of the helper that the
    /// helper machine of the kit names (KIT7), else of the first helper of
    /// `agent.set`, or that there is none; the label is costume (mc.yaml).
    fn helper_state_word(&self) -> String {
        let machine = &self.helper;
        let named = machine
            .named()
            .filter(|_| machine.state() != chora_kit::helper::State::NoHelper)
            .map(|(_, raw, _)| raw);
        let Some(raw) = named.or_else(|| self.agents.first().map(|a| a.state.as_str())) else {
            let language = chora_kit::words::Language::of_session();
            return chora_kit::words::Word::NoHelperDoor
                .text(language)
                .to_owned();
        };
        let state = self.settings.value.states.get(raw);
        let words = state.and_then(|s| s.label.as_deref()).unwrap_or(raw);
        let mut letters = words.chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default()
    }

    /// The notes of a list that folds: each on one line, the time in the
    /// margin style and the words in the reading face beside it, a longer
    /// note wrapping under its first word.
    fn note_items(
        &self,
        slot: i32,
        id: &str,
        content: &Content,
        (title, text): (&str, &str),
    ) -> Vec<Item> {
        let mut items = Vec::new();
        if !title.is_empty() {
            let props = self.content_type(content, true).props(title);
            items.push(Item::text(format!("{id}-title"), slot, props, true));
        }
        let baseline = self.settings.value.scale().baseline;
        let note = self.ty("margin", None);
        let body = self.content_type(content, false);
        let x = chora_kit::hud::LABEL_COLUMN;
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        for (i, line) in lines.enumerate() {
            let Some((time, words)) = split_time(line) else {
                let props = body.props(line);
                items.push(Item::text(format!("{id}-{i}"), slot, props, false));
                continue;
            };
            items.push(Item {
                before: if i > 0 { baseline } else { 0.0 },
                ..Item::text(format!("{id}-{i}-time"), slot, note.props(time), false)
            });
            items.push(Item {
                put: Put::Row,
                x,
                ..Item::text(format!("{id}-{i}"), slot, body.props(words), false)
            });
        }
        items
    }

    /// A text that folds while the chat is open: its head with the count
    /// of its lines, and `Show` flush right.
    fn folded_items(
        &self,
        slot: i32,
        id: &str,
        content: &Content,
        (title, text): (&str, &str),
    ) -> Vec<Item> {
        let count = text.lines().filter(|l| !l.trim().is_empty()).count();
        let head = format!("{title}  {count}");
        let props = self.content_type(content, true).props(&head);
        let mut items = vec![Item::text(format!("{id}-title"), slot, props, true)];
        if count > 0 {
            let props = self.ty("margin", None).props("Show");
            items.push(Item {
                put: Put::End,
                hit: Some("chat:close".into()),
                ..Item::text(format!("{id}-show"), slot, props, false)
            });
        }
        items
    }

    /// Whether the open settings leave the other contents of their side no
    /// room in a large text size.
    fn settings_need_the_side(&self) -> bool {
        let config = &self.settings.value;
        let lines = f64::from(self.output_size()[1]) / config.scale().baseline;
        let large = config.zoom() > 1.0;
        self.rows.is_some() && !self.chat.open && large && lines < SETTINGS_LINES
    }

    /// The letters and the lines of the full key list as parts of those of
    /// the other texts, so that all `rows` of it fit the side in a large
    /// text size: first the lines come closer, then the letters give way.
    fn list_size(&self, ty: &Type, rows: &[crate::keys::Row]) -> [f64; 2] {
        let config = &self.settings.value;
        let (zoom, b) = (config.zoom(), config.scale().baseline);
        if zoom <= 1.0 {
            return [1.0; 2];
        }
        let [width, height] = self.output_size().map(f64::from);
        let column = fit::column_width(config.regions.get(Region::Right).size, b, width);
        let free = ((height / b).floor() - LIST_TOP) * b;
        let line = |size: f64| {
            let ty = ty.times(size / zoom, 1.0);
            let words = column - FULL_LIST_WORDS * size;
            let lines = rows.iter().map(|row| ty.lines_at(&row.words, words));
            let count: u32 = lines.map(|n| u32::try_from(n).unwrap_or(1).max(1)).sum();
            (free / f64::from(count + 1) / ty.line).min(1.0)
        };
        let clear = |size: f64| line(size) * ty.line >= LEAST_LINE * ty.size * size / zoom;
        let size = zoom::largest(zoom, clear);
        [size / zoom, line(size)]
    }

    /// The rows of the key list: the key in the text color, its words in
    /// the margin color beside it, and a head over them. In a full side the
    /// rows of the short list give way, but not the first, which opens the
    /// whole list.
    fn key_items(&self, slot: i32, name: &str, content: &Content, region: Region) -> Vec<Item> {
        if self.chat.open {
            return Vec::new();
        }
        if let Some(open) = self.rows {
            return self.rows_items(slot, content, region, open);
        }
        let config = &self.settings.value;
        let full = self.keys == crate::keys::List::All;
        let plain = self.page_keys_work();
        let window = (self.used_page()).is_some_and(|page| self.windows.contains_key(page));
        let holder = crate::keys::Holder::of(plain, window);
        let ty = self.content_type(content, false);
        let (rows, [size, line], words_x) = if full {
            let rows = crate::keys::all(config, holder);
            let size = self.list_size(&ty, &rows);
            (rows, size, FULL_LIST_WORDS * size[0])
        } else {
            let rows = crate::keys::short(config, holder);
            (rows, [1.0; 2], chora_kit::hud::LABEL_COLUMN)
        };
        let id = format!("{}-{name}", self.region_id(region));
        let title = crate::keys::title(full);
        let head = self
            .content_type(content, true)
            .times(size, line)
            .props(title);
        let mut items = vec![Item {
            put: if full { Put::Foot } else { Put::FootRule },
            ..Item::text(format!("{id}-title"), slot, head, true)
        }];
        let words = ty.times(size, line);
        let mut ty = words.clone();
        ty.color = config.colors().get("text").copied().unwrap_or(ty.color);
        for (i, row) in rows.iter().enumerate() {
            let mut props = ty.props(&row.key);
            props.weight = Some(500);
            items.push(Item {
                put: Put::Foot,
                shed: !full && i > 0,
                hit: row.binding.as_ref().map(|b| format!("key:{b}")),
                ..Item::text(format!("{id}-{i}-key"), slot, props, false)
            });
            items.push(Item {
                put: Put::FootRow,
                x: words_x,
                shed: !full && i > 0,
                ..Item::text(
                    format!("{id}-{i}-words"),
                    slot,
                    words.props(&row.words),
                    false,
                )
            });
        }
        items
            .into_iter()
            .map(|item| Item { line, ..item })
            .collect()
    }

    /// The doors at the foot of a side: a word for each action that has a
    /// key, three in a line, clicked like its key. They stay while the chat is
    /// open (MH-2): its box ends one baseline above the foot, the doors being
    /// the mouse path of the rc bar. The full key list leaves them out: its
    /// rows are clickable and hold the same keys (rpx1-9).
    fn door_items(&self, slot: i32, name: &str, content: &Content, region: Region) -> Vec<Item> {
        if self.keys == crate::keys::List::All {
            return Vec::new();
        }
        let id = format!("{}-{name}", self.region_id(region));
        let mut ty = self.content_type(content, false);
        ty.color = self
            .settings
            .value
            .colors()
            .get("text")
            .copied()
            .unwrap_or(ty.color);
        let volume = self.volume_words();
        let german = chora_kit::words::Language::of_session() == chora_kit::words::Language::De;
        let words = DOORS.map(|door| {
            let text = match door {
                "programs" if german => "Programme",
                "programs" => "Programs",
                "lock" if german => "Sperren",
                "lock" => "Lock",
                "power" if german => "Ausschalten",
                "power" => "Power",
                "screenshot" if german => "Bild",
                "screenshot" => "Screenshot",
                "settings" if german => "Einstellungen",
                "settings" => "Settings",
                _ => volume.as_str(),
            };
            (door, text)
        });
        let mut items = Vec::new();
        for (i, (door, text)) in words.into_iter().enumerate() {
            let column = i % DOORS_PER_LINE;
            #[allow(clippy::cast_precision_loss, reason = "below 3")]
            let x = column as f64 * DOOR_STEP;
            let put = if column == 0 {
                Put::FootStart
            } else {
                Put::FootRow
            };
            items.push(Item {
                put,
                x,
                hit: Some(format!("door:{door}")),
                ..Item::text(format!("{id}-{door}"), slot, ty.props(text), i == 0)
            });
        }
        items
    }

    /// The task card of the screencast: the title of the task, the state
    /// of the recording under it, and the door at the end of the state
    /// line: Start while nothing records, Stop while it does. The state
    /// line is the sign that the screen is recorded, so it is in the
    /// accent while it records.
    fn screencast_items(
        &self,
        slot: i32,
        name: &str,
        content: &Content,
        region: Region,
    ) -> Vec<Item> {
        let id = format!("{}-{name}", self.region_id(region));
        let language = chora_kit::words::Language::of_session();
        let word = |w: chora_kit::words::Word| w.text(language);
        let title = if content.title.is_empty() {
            word(chora_kit::words::Word::ScreencastTitle)
        } else {
            content.title.as_str()
        };
        let head = self.content_type(content, true).props(title);
        let mut margin = self.content_type(content, false);
        if self.recording().recording {
            margin.color = (self.settings.value.colors())
                .get("accent")
                .copied()
                .unwrap_or(margin.color);
        }
        let (door, hit) = if self.recording().recording {
            (word(chora_kit::words::Word::Stop), "screencast:stop")
        } else {
            (
                word(chora_kit::words::Word::ScreencastStart),
                "screencast:start",
            )
        };
        vec![
            Item::text(format!("{id}-title"), slot, head, true),
            Item::text(
                format!("{id}-state"),
                slot,
                margin.props(self.screencast_words()),
                false,
            ),
            Item {
                put: Put::End,
                hit: Some(hit.into()),
                ..Item::text(format!("{id}-door"), slot, margin.props(door), false)
            },
        ]
    }

    /// The words of the volume door: the level, or why there is none.
    fn volume_words(&self) -> String {
        let language = chora_kit::words::Language::of_session();
        let title = chora_kit::words::Word::Volume.text(language);
        match self.volume_reading {
            Some(reading @ chora_kit::volume::Reading::Level(volume)) if !volume.muted => {
                format!("{title} {}", reading.words(language))
            }
            Some(reading) => reading.words(language),
            None => title.to_owned(),
        }
    }
}
