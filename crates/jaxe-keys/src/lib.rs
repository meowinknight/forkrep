//! Key bindings for jaxe's in-game windows, and the state machine of the F1 menu that shows and
//! changes them. No Windows calls here: keys are Windows virtual-key codes (`VK_*`) as plain
//! numbers, so it all runs, and is tested, anywhere. The panel module polls the keyboard and
//! paints [`Menu::lines`]; it calls [`Menu::press`] with each key that went down.
//!
//! The bindings are kept in a small text file (see [`Keymap::to_text`]).

pub mod pad;

use std::fmt;
use std::path::{Path, PathBuf};

use pad::{PadBindings, PadInput, Profile};

/// What a key can be bound to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Opens and closes the key bindings menu.
    Menu,
    /// Shows and hides the stats panel.
    Panel,
}

impl Action {
    pub const ALL: [Action; 2] = [Action::Menu, Action::Panel];

    /// The words of the menu: capitals, digits and a few marks, which the panel's font can draw.
    pub fn label(self) -> &'static str {
        match self {
            Action::Menu => "OPEN THIS MENU",
            Action::Panel => "SHOW STATS PANEL",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Action::Menu => "menu",
            Action::Panel => "panel",
        }
    }

    fn index(self) -> usize {
        Action::ALL.iter().position(|&a| a == self).unwrap_or(0)
    }

    pub fn default_key(self) -> Key {
        match self {
            Action::Menu => Key(0x70),  // F1
            Action::Panel => Key(0x72), // F3
        }
    }
}

/// A Windows virtual-key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key(pub u8);

/// Keys with a name here can be bound, and are the ones to poll while a key is being chosen.
const NAMES: &[(u8, &str)] = &[
    (0x01, "LMB"),
    (0x02, "RMB"),
    (0x04, "MMB"),
    (0x08, "BACKSPACE"),
    (0x09, "TAB"),
    (0x0D, "ENTER"),
    (0x13, "PAUSE"),
    (0x14, "CAPSLOCK"),
    (0x1B, "ESCAPE"),
    (0x20, "SPACE"),
    (0x21, "PAGEUP"),
    (0x22, "PAGEDOWN"),
    (0x23, "END"),
    (0x24, "HOME"),
    (0x25, "LEFT"),
    (0x26, "UP"),
    (0x27, "RIGHT"),
    (0x28, "DOWN"),
    (0x2D, "INSERT"),
    (0x2E, "DELETE"),
    (0x6A, "NUMMULTIPLY"),
    (0x6B, "NUMADD"),
    (0x6D, "NUMSUBTRACT"),
    (0x6E, "NUMDECIMAL"),
    (0x6F, "NUMDIVIDE"),
    (0x91, "SCROLLLOCK"),
    (0xA0, "LSHIFT"),
    (0xA1, "RSHIFT"),
    (0xA2, "LCTRL"),
    (0xA3, "RCTRL"),
    (0xA4, "LALT"),
    (0xA5, "RALT"),
    (0xBA, "SEMICOLON"),
    (0xBB, "EQUALS"),
    (0xBC, "COMMA"),
    (0xBD, "MINUS"),
    (0xBE, "PERIOD"),
    (0xBF, "SLASH"),
    (0xC0, "TILDE"),
    (0xDB, "LBRACKET"),
    (0xDC, "BACKSLASH"),
    (0xDD, "RBRACKET"),
    (0xDE, "QUOTE"),
];

const ESCAPE: Key = Key(0x1B);
const ENTER: Key = Key(0x0D);
const UP: Key = Key(0x26);
const DOWN: Key = Key(0x28);
const DELETE: Key = Key(0x2E);
const INSERT: Key = Key(0x2D);

impl Key {
    /// The name shown and written: `F1`..`F24`, `A`..`Z`, `0`..`9`, `NUM0`..`NUM9`, or from the table.
    pub fn name(self) -> Option<String> {
        let Key(vk) = self;
        match vk {
            0x70..=0x87 => Some(format!("F{}", vk - 0x6F)),
            0x30..=0x39 | 0x41..=0x5A => Some(char::from(vk).to_string()),
            0x60..=0x69 => Some(format!("NUM{}", vk - 0x60)),
            _ => NAMES
                .iter()
                .find(|&&(code, _)| code == vk)
                .map(|&(_, n)| n.to_owned()),
        }
    }

    /// The key of a name, in any case.
    pub fn from_name(name: &str) -> Option<Key> {
        let name = name.trim().to_ascii_uppercase();
        if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()) {
            return (1..=24).contains(&n).then(|| Key(0x6F + n));
        }
        if let Some(n) = name.strip_prefix("NUM").and_then(|n| n.parse::<u8>().ok()) {
            return (n <= 9).then(|| Key(0x60 + n));
        }
        if let [c] = name.as_bytes() {
            return (c.is_ascii_digit() || c.is_ascii_uppercase()).then_some(Key(*c));
        }
        NAMES
            .iter()
            .find(|&&(_, n)| n == name)
            .map(|&(code, _)| Key(code))
    }

    /// Keys the menu itself needs while it is open, so that they cannot be taken.
    pub fn reserved(self) -> bool {
        [ESCAPE, ENTER, UP, DOWN, DELETE, INSERT].contains(&self)
    }

    /// A mouse button (`LMB`, `RMB`, `MMB`): it can press a controller input but is no
    /// key for the menu or the panel.
    pub fn is_mouse(self) -> bool {
        matches!(self.0, 0x01 | 0x02 | 0x04)
    }

    /// Whether it can be bound to one of the menu's own actions.
    pub fn bindable(self) -> bool {
        !self.reserved() && !self.is_mouse() && self.name().is_some()
    }

    /// Every key that can be bound, for polling while one is being chosen.
    pub fn all_bindable() -> impl Iterator<Item = Key> {
        (1u8..=254).map(Key).filter(|k| k.bindable())
    }

    /// Every key and mouse button the open menu looks at: those that can be bound and those
    /// it needs itself. (Whatever has no name is left out.)
    pub fn polled() -> impl Iterator<Item = Key> {
        (1u8..=254).map(Key).filter(|k| k.name().is_some())
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(n) => f.write_str(&n),
            None => write!(f, "KEY{}", self.0),
        }
    }
}

/// Why a key could not be bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reserved;

/// Which key each action has. Always one key each, and never the same key twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keymap {
    keys: [Key; Action::ALL.len()],
}

impl Default for Keymap {
    fn default() -> Self {
        Keymap {
            keys: Action::ALL.map(Action::default_key),
        }
    }
}

impl Keymap {
    pub fn get(&self, action: Action) -> Key {
        self.keys[action.index()]
    }

    /// Which action a key is bound to.
    pub fn action_of(&self, key: Key) -> Option<Action> {
        Action::ALL.into_iter().find(|&a| self.get(a) == key)
    }

    /// Binds `key` to `action`. If another action had the key, it takes the one `action` had
    /// (the two swap), and its name is returned.
    pub fn set(&mut self, action: Action, key: Key) -> Result<Option<Action>, Reserved> {
        if !key.bindable() {
            return Err(Reserved);
        }
        let old = self.get(action);
        let other = self.action_of(key).filter(|&a| a != action);
        if let Some(other) = other {
            self.keys[other.index()] = old;
        }
        self.keys[action.index()] = key;
        Ok(other)
    }

    /// Puts an action back to its default key (swapping with whoever has it).
    pub fn reset(&mut self, action: Action) -> Option<Action> {
        self.set(action, action.default_key()).ok().flatten()
    }

    /// The file's text: `name = KEY` lines.
    pub fn to_text(&self) -> String {
        let mut out = String::from(
            "# jaxe key bindings (change them with F1 in the game, or here).\n\
             # Names: F1-F24, A-Z, 0-9, NUM0-NUM9, SPACE, TAB, HOME, END, INSERT, PAGEUP, ...\n",
        );
        for a in Action::ALL {
            out.push_str(&format!("{} = {}\n", a.id(), self.get(a)));
        }
        out
    }

    /// Reads the text of a file. Whatever is wrong with a line (an unknown action or key, a
    /// reserved key) is left out, so the action keeps its default; the result is always valid.
    pub fn parse(text: &str) -> Keymap {
        let mut map = Keymap::default();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((name, key)) = line.split_once('=') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let (Some(action), Some(key)) = (
                Action::ALL.into_iter().find(|a| a.id() == name),
                Key::from_name(key),
            ) else {
                continue;
            };
            let _ = map.set(action, key);
        }
        map
    }

    /// Where the bindings are kept: `%LOCALAPPDATA%\jaxe\keys.txt`.
    pub fn default_path() -> Option<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("jaxe").join("keys.txt"))
    }

    /// The bindings in the file, or the defaults if there is none (or it cannot be read).
    pub fn load(path: &Path) -> Keymap {
        std::fs::read_to_string(path)
            .map(|t| Keymap::parse(&t))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_text())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Closed,
    Browsing,
    /// Waiting for the key the selected line is to have.
    Capturing,
}

/// What a key press asks of the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    /// Show or hide the stats panel.
    TogglePanel,
    /// The menu and panel keys changed: save them.
    Changed,
    /// The keyboard and mouse to controller bindings changed: save and publish them.
    PadChanged,
}

/// A line of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    App(Action),
    Pad(PadInput),
}

const TOTAL: usize = Action::ALL.len() + PadInput::COUNT;
/// How many lines the menu shows at a time.
pub const VISIBLE: usize = 11;

fn entry(index: usize) -> Entry {
    match Action::ALL.get(index) {
        Some(&a) => Entry::App(a),
        None => Entry::Pad(PadInput::ALL[(index - Action::ALL.len()).min(PadInput::COUNT - 1)]),
    }
}

/// A line of the menu as shown: what it is for and its keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub selected: bool,
    /// Waiting for the key to give it.
    pub capturing: bool,
    pub label: &'static str,
    /// The keys, as words; `PRESS A KEY` while one is awaited.
    pub key: String,
}

/// What the menu shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub title: &'static str,
    /// Which default layout the controller lines start from.
    pub profile: &'static str,
    /// The lines in view (at most [`VISIBLE`]).
    pub rows: Vec<Row>,
    /// The selected line's place, from 1, and how many lines there are.
    pub place: (usize, usize),
    /// What the last press did; empty if nothing to say.
    pub status: String,
    pub footer: &'static str,
}

/// The F1 menu: the key bindings, one selected, changed by pressing the new key.
#[derive(Clone, Debug)]
pub struct Menu {
    state: State,
    selected: usize,
    /// The key being awaited is added to the line's keys instead of replacing them.
    adding: bool,
    status: String,
    profile: Profile,
}

impl Default for Menu {
    fn default() -> Self {
        Menu::new(Profile::Basic)
    }
}

impl Menu {
    /// A closed menu whose controller lines start from `profile`'s keys.
    pub fn new(profile: Profile) -> Menu {
        Menu {
            state: State::Closed,
            selected: 0,
            adding: false,
            status: String::new(),
            profile,
        }
    }

    pub fn is_open(&self) -> bool {
        self.state != State::Closed
    }

    /// Whether the next key is to become a binding. Then every bindable key is polled, not
    /// only those already bound.
    pub fn is_capturing(&self) -> bool {
        self.state == State::Capturing
    }

    fn selected_entry(&self) -> Entry {
        entry(self.selected)
    }

    fn start_capture(&mut self, adding: bool) {
        self.state = State::Capturing;
        self.adding = adding;
        self.status.clear();
    }

    /// A key (or mouse button) went down, once per press as the panel finds it.
    pub fn press(&mut self, map: &mut Keymap, pad: &mut PadBindings, key: Key) -> Effect {
        match self.state {
            State::Closed => {
                if key == map.get(Action::Menu) {
                    self.state = State::Browsing;
                    self.status.clear();
                    Effect::None
                } else if key == map.get(Action::Panel) {
                    Effect::TogglePanel
                } else {
                    Effect::None
                }
            }
            State::Browsing => self.browse(map, pad, key),
            State::Capturing => self.capture(map, pad, key),
        }
    }

    fn browse(&mut self, map: &mut Keymap, pad: &mut PadBindings, key: Key) -> Effect {
        if key == ESCAPE || key == map.get(Action::Menu) {
            self.state = State::Closed;
            return Effect::None;
        }
        if key == map.get(Action::Panel) {
            return Effect::TogglePanel;
        }
        if key == UP {
            self.selected = (self.selected + TOTAL - 1) % TOTAL;
            self.status.clear();
        } else if key == DOWN {
            self.selected = (self.selected + 1) % TOTAL;
            self.status.clear();
        } else if key == ENTER {
            self.start_capture(false);
        } else if key == INSERT {
            if matches!(self.selected_entry(), Entry::Pad(_)) {
                self.start_capture(true);
            } else {
                self.status = "ONLY CONTROLLER LINES TAKE A SECOND KEY".to_owned();
            }
        } else if key == DELETE {
            return match self.selected_entry() {
                Entry::App(action) => {
                    let default = action.default_key();
                    if let Some(input) = pad.input_of(default, self.profile) {
                        self.status = format!("DEFAULT KEY IS USED FOR {}", input.label());
                        return Effect::None;
                    }
                    self.status = match map.reset(action) {
                        Some(other) => {
                            format!("RESET. {} SWAPPED TO {}", other.short(), map.get(other))
                        }
                        None => "RESET TO DEFAULT".to_owned(),
                    };
                    Effect::Changed
                }
                Entry::Pad(input) => {
                    self.status = match pad.reset(input, self.profile) {
                        Some(from) => format!("RESET. TOOK A KEY FROM {}", from.label()),
                        None => "RESET TO DEFAULT".to_owned(),
                    };
                    Effect::PadChanged
                }
            };
        }
        Effect::None
    }

    fn capture(&mut self, map: &mut Keymap, pad: &mut PadBindings, key: Key) -> Effect {
        if key == ESCAPE {
            self.state = State::Browsing;
            self.status = "CANCELLED".to_owned();
            return Effect::None;
        }
        match self.selected_entry() {
            Entry::App(action) => {
                if let Some(input) = pad.input_of(key, self.profile) {
                    self.status = format!("IN USE FOR {}", input.label());
                    return Effect::None;
                }
                match map.set(action, key) {
                    Ok(swapped) => {
                        self.state = State::Browsing;
                        self.status = match swapped {
                            Some(other) => {
                                format!("SET. {} SWAPPED TO {}", other.short(), map.get(other))
                            }
                            None => "SET".to_owned(),
                        };
                        Effect::Changed
                    }
                    Err(Reserved) => {
                        self.status = "THAT KEY CANNOT BE USED HERE. TRY ANOTHER".to_owned();
                        Effect::None
                    }
                }
            }
            Entry::Pad(input) => {
                if let Some(action) = map.action_of(key) {
                    self.status = format!("IN USE: {}", action.label());
                    return Effect::None;
                }
                let result = if self.adding {
                    pad.add(input, key, self.profile)
                } else {
                    pad.set(input, key, self.profile)
                };
                match result {
                    Ok(from) => {
                        self.state = State::Browsing;
                        self.status = match from {
                            Some(other) => format!("SET. TAKEN FROM {}", other.label()),
                            None => "SET".to_owned(),
                        };
                        Effect::PadChanged
                    }
                    Err(pad::NoName) => {
                        self.status = "THAT KEY CANNOT BE USED. TRY ANOTHER".to_owned();
                        Effect::None
                    }
                }
            }
        }
    }

    /// What the menu shows now, as the panel paints it. All text is only what the panel's font
    /// draws (capitals, digits, space and `. / - > | % :`).
    pub fn view(&self, map: &Keymap, pad: &PadBindings) -> View {
        let top = self
            .selected
            .saturating_sub(VISIBLE / 2)
            .min(TOTAL.saturating_sub(VISIBLE));
        let rows = (top..TOTAL.min(top + VISIBLE))
            .map(|i| {
                let capturing = i == self.selected && self.is_capturing();
                let (label, keys) = match entry(i) {
                    Entry::App(a) => (a.label(), map.get(a).to_string()),
                    Entry::Pad(p) => {
                        let names: Vec<String> = pad
                            .keys(p, self.profile)
                            .iter()
                            .map(Key::to_string)
                            .collect();
                        (
                            p.label(),
                            if names.is_empty() {
                                "NONE".to_owned()
                            } else {
                                names.join(" ")
                            },
                        )
                    }
                };
                Row {
                    selected: i == self.selected,
                    capturing,
                    label,
                    key: if capturing {
                        (if self.adding {
                            "PRESS A KEY TO ADD"
                        } else {
                            "PRESS A KEY"
                        })
                        .to_owned()
                    } else {
                        keys
                    },
                }
            })
            .collect();
        View {
            title: "KEY BINDINGS",
            profile: match self.profile {
                Profile::Basic => "KEYBOARD AND MOUSE TO CONTROLLER: BASIC LAYOUT",
                Profile::Pc => "KEYBOARD AND MOUSE TO CONTROLLER: PC LAYOUT",
            },
            rows,
            place: (self.selected + 1, TOTAL),
            status: self.status.clone(),
            footer: if self.is_capturing() {
                "PRESS A KEY OR MOUSE BUTTON.  ESC CANCELS"
            } else {
                "UP/DOWN MOVE  ENTER SET  INSERT ADD  DELETE RESET  ESC CLOSE"
            },
        }
    }

    /// [`Menu::view`] as lines of text.
    pub fn lines(&self, map: &Keymap, pad: &PadBindings) -> Vec<String> {
        let v = self.view(map, pad);
        let mut out = vec![v.title.to_owned(), v.profile.to_owned()];
        for r in &v.rows {
            out.push(format!(
                "{} {:<18}{}",
                if r.selected { ">" } else { " " },
                r.label,
                r.key
            ));
        }
        out.push(format!("{}/{}", v.place.0, v.place.1));
        if !v.status.is_empty() {
            out.push(v.status);
        }
        out.push(v.footer.to_owned());
        out
    }
}

impl Action {
    fn short(self) -> &'static str {
        match self {
            Action::Menu => "MENU",
            Action::Panel => "PANEL",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(name: &str) -> Key {
        Key::from_name(name).unwrap()
    }

    #[test]
    fn names_round_trip_for_every_bindable_key() {
        for key in Key::all_bindable() {
            let name = key.name().unwrap();
            assert_eq!(Key::from_name(&name), Some(key), "{name}");
            assert_eq!(Key::from_name(&name.to_lowercase()), Some(key));
        }
        assert_eq!(k("f1"), Key(0x70));
        assert_eq!(k("F24"), Key(0x87));
        assert_eq!(Key::from_name("F25"), None);
        assert_eq!(Key::from_name("nonsense"), None);
    }

    #[test]
    fn the_defaults_are_f1_and_f3() {
        let m = Keymap::default();
        assert_eq!(m.get(Action::Menu), k("F1"));
        assert_eq!(m.get(Action::Panel), k("F3"));
    }

    #[test]
    fn reserved_keys_cannot_be_bound() {
        let mut m = Keymap::default();
        for name in ["ESCAPE", "ENTER", "UP", "DOWN", "DELETE"] {
            assert_eq!(m.set(Action::Panel, k(name)), Err(Reserved), "{name}");
        }
        assert_eq!(
            m.set(Action::Panel, Key(0xE8)),
            Err(Reserved),
            "a key without a name"
        );
        assert_eq!(m, Keymap::default());
    }

    #[test]
    fn taking_a_used_key_swaps() {
        let mut m = Keymap::default();
        assert_eq!(m.set(Action::Panel, k("F1")), Ok(Some(Action::Menu)));
        assert_eq!(m.get(Action::Panel), k("F1"));
        assert_eq!(m.get(Action::Menu), k("F3"));
        // Setting the key it already has changes nothing.
        assert_eq!(m.set(Action::Panel, k("F1")), Ok(None));
        assert_eq!(m.reset(Action::Panel), Some(Action::Menu));
        assert_eq!(m, Keymap::default());
    }

    #[test]
    fn text_round_trips_and_bad_lines_are_ignored() {
        let mut m = Keymap::default();
        m.set(Action::Menu, k("F9")).unwrap();
        m.set(Action::Panel, k("HOME")).unwrap();
        assert_eq!(Keymap::parse(&m.to_text()), m);

        let messy =
            "# c\nmenu = f7  # trailing\npanel = ESCAPE\nnothing = F2\nno equals sign\npanel=\n";
        let p = Keymap::parse(messy);
        assert_eq!(p.get(Action::Menu), k("F7"));
        assert_eq!(
            p.get(Action::Panel),
            k("F3"),
            "a reserved key leaves the default"
        );
        // The same key twice never gives two actions the one key.
        let twice = Keymap::parse("menu = F5\npanel = F5\n");
        assert_ne!(twice.get(Action::Menu), twice.get(Action::Panel));
    }

    #[test]
    fn the_file_is_saved_and_loaded() {
        let dir = std::env::temp_dir().join(format!("jaxe-keys-test-{}", std::process::id()));
        let path = dir.join("sub").join("keys.txt");
        let mut m = Keymap::default();
        m.set(Action::Panel, k("F6")).unwrap();
        m.save(&path).unwrap();
        assert_eq!(Keymap::load(&path), m);
        assert_eq!(Keymap::load(&dir.join("missing.txt")), Keymap::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn fresh() -> (Keymap, PadBindings, Menu) {
        (Keymap::default(), PadBindings::default(), Menu::default())
    }

    #[test]
    fn closed_menu_opens_on_its_key_and_toggles_the_panel() {
        let (mut m, mut p, mut menu) = fresh();
        assert_eq!(menu.press(&mut m, &mut p, k("A")), Effect::None);
        assert!(!menu.is_open());
        assert_eq!(menu.press(&mut m, &mut p, k("F3")), Effect::TogglePanel);
        assert_eq!(menu.press(&mut m, &mut p, k("F1")), Effect::None);
        assert!(menu.is_open());
        assert_eq!(menu.press(&mut m, &mut p, k("ESCAPE")), Effect::None);
        assert!(!menu.is_open());
    }

    #[test]
    fn changing_a_menu_key_in_the_menu() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1")); // open, "open this menu" selected
        menu.press(&mut m, &mut p, k("DOWN")); // "show stats panel"
        assert_eq!(menu.press(&mut m, &mut p, k("ENTER")), Effect::None);
        assert!(menu.is_capturing());
        // A reserved key is refused and it keeps waiting.
        assert_eq!(menu.press(&mut m, &mut p, k("DELETE")), Effect::None);
        assert!(menu.is_capturing());
        // So is a mouse button, and a key a controller input has.
        assert_eq!(menu.press(&mut m, &mut p, k("LMB")), Effect::None);
        assert_eq!(menu.press(&mut m, &mut p, k("W")), Effect::None);
        assert!(menu.is_capturing());
        assert_eq!(menu.press(&mut m, &mut p, k("F6")), Effect::Changed);
        assert!(!menu.is_capturing());
        assert_eq!(m.get(Action::Panel), k("F6"));
        menu.press(&mut m, &mut p, k("ESCAPE"));
        assert_eq!(menu.press(&mut m, &mut p, k("F3")), Effect::None);
        assert_eq!(menu.press(&mut m, &mut p, k("F6")), Effect::TogglePanel);
    }

    #[test]
    fn escape_cancels_and_delete_resets_and_a_taken_key_swaps() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1"));
        menu.press(&mut m, &mut p, k("ENTER"));
        assert_eq!(menu.press(&mut m, &mut p, k("ESCAPE")), Effect::None);
        assert!(menu.is_open() && !menu.is_capturing());
        assert_eq!(
            (m.clone(), p.clone()),
            (Keymap::default(), PadBindings::default())
        );
        // Give "open this menu" F3: the panel gets F1.
        menu.press(&mut m, &mut p, k("ENTER"));
        assert_eq!(menu.press(&mut m, &mut p, k("F3")), Effect::Changed);
        assert_eq!(
            (m.get(Action::Menu), m.get(Action::Panel)),
            (k("F3"), k("F1"))
        );
        assert!(menu.lines(&m, &p).iter().any(|l| l.contains("SWAPPED")));
        assert_eq!(menu.press(&mut m, &mut p, k("DELETE")), Effect::Changed);
        assert_eq!(m, Keymap::default());
    }

    /// Moves down to the controller line of `input`.
    fn go_to(menu: &mut Menu, m: &mut Keymap, p: &mut PadBindings, input: PadInput) {
        let at = Action::ALL.len() + PadInput::ALL.iter().position(|&i| i == input).unwrap();
        for _ in 0..at {
            menu.press(m, p, k("DOWN"));
        }
    }

    /// Moves down from the line of `from` to the line of `to` (which is below it).
    fn go_to_from(
        menu: &mut Menu,
        from: PadInput,
        to: PadInput,
        m: &mut Keymap,
        p: &mut PadBindings,
    ) {
        let index = |i: PadInput| PadInput::ALL.iter().position(|&x| x == i).unwrap();
        for _ in index(from)..index(to) {
            menu.press(m, p, k("DOWN"));
        }
    }

    #[test]
    fn changing_a_controller_line() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1"));
        go_to(&mut menu, &mut m, &mut p, PadInput::A);
        menu.press(&mut m, &mut p, k("ENTER"));
        // The menu's own keys are refused; Escape is the only key that cancels.
        assert_eq!(menu.press(&mut m, &mut p, k("F3")), Effect::None);
        assert!(menu.is_capturing());
        // Z is the left trigger: A takes it from there.
        assert_eq!(menu.press(&mut m, &mut p, k("Z")), Effect::PadChanged);
        assert_eq!(p.keys(PadInput::A, Profile::Basic), vec![k("Z")]);
        assert_eq!(p.keys(PadInput::Lt, Profile::Basic), vec![]);
        assert!(
            menu.lines(&m, &p)
                .iter()
                .any(|l| l.contains("TAKEN FROM LEFT TRIGGER"))
        );
        // Arrow keys and Enter can be chosen for a controller line.
        menu.press(&mut m, &mut p, k("ENTER"));
        assert_eq!(menu.press(&mut m, &mut p, k("ENTER")), Effect::PadChanged);
        assert_eq!(p.keys(PadInput::A, Profile::Basic), vec![k("ENTER")]);
        // Insert adds a second key, Delete puts the defaults back.
        menu.press(&mut m, &mut p, k("INSERT"));
        assert!(menu.is_capturing());
        assert_eq!(menu.press(&mut m, &mut p, k("SPACE")), Effect::PadChanged);
        assert_eq!(
            p.keys(PadInput::A, Profile::Basic),
            vec![k("ENTER"), k("SPACE")]
        );
        assert_eq!(menu.press(&mut m, &mut p, k("DELETE")), Effect::PadChanged);
        assert_eq!(p.keys(PadInput::A, Profile::Basic), vec![k("ENTER")]);
        // Resetting A does not give the left trigger its Z back; resetting that line does.
        assert_eq!(p.keys(PadInput::Lt, Profile::Basic), vec![]);
        go_to_from(&mut menu, PadInput::A, PadInput::Lt, &mut m, &mut p);
        menu.press(&mut m, &mut p, k("DELETE"));
        assert_eq!(p.keys(PadInput::Lt, Profile::Basic), vec![k("Z")]);
        assert_eq!(p, PadBindings::default());
    }

    #[test]
    fn a_second_key_only_on_controller_lines() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1"));
        assert_eq!(menu.press(&mut m, &mut p, k("INSERT")), Effect::None);
        assert!(!menu.is_capturing());
    }

    #[test]
    fn the_mouse_can_be_given_to_a_controller_line() {
        let mut menu = Menu::new(Profile::Pc);
        let (mut m, mut p) = (Keymap::default(), PadBindings::default());
        menu.press(&mut m, &mut p, k("F1"));
        go_to(&mut menu, &mut m, &mut p, PadInput::B);
        menu.press(&mut m, &mut p, k("ENTER"));
        assert_eq!(menu.press(&mut m, &mut p, k("MMB")), Effect::PadChanged);
        assert_eq!(p.input_of(k("MMB"), Profile::Pc), Some(PadInput::B));
        assert_eq!(
            p.keys(PadInput::R3, Profile::Pc),
            vec![k("C"), k("CAPSLOCK"), k("H")]
        );
    }

    #[test]
    fn the_window_scrolls_with_the_selection() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1"));
        let first = menu.view(&m, &p);
        assert_eq!(first.rows.len(), VISIBLE);
        assert_eq!(first.place, (1, TOTAL));
        assert_eq!(first.rows[0].label, "OPEN THIS MENU");
        menu.press(&mut m, &mut p, k("UP")); // wraps to the last line
        let last = menu.view(&m, &p);
        assert_eq!(last.place, (TOTAL, TOTAL));
        assert_eq!(last.rows.len(), VISIBLE);
        assert!(last.rows.last().unwrap().selected);
        assert_eq!(last.rows.last().unwrap().label, "LOOK RIGHT");
        // Every line is reached exactly once on the way down.
        let mut seen = Vec::new();
        for _ in 0..TOTAL {
            menu.press(&mut m, &mut p, k("DOWN"));
            let v = menu.view(&m, &p);
            assert_eq!(v.rows.iter().filter(|r| r.selected).count(), 1);
            seen.push(v.rows.iter().find(|r| r.selected).unwrap().label);
        }
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), TOTAL);
    }

    #[test]
    fn the_view_shows_the_capture() {
        let (mut m, mut p, mut menu) = fresh();
        menu.press(&mut m, &mut p, k("F1"));
        menu.press(&mut m, &mut p, k("ENTER"));
        let v = menu.view(&m, &p);
        assert!(v.rows[0].capturing);
        assert_eq!(v.rows[0].key, "PRESS A KEY");
        assert!(v.footer.contains("ESC CANCELS"));
    }

    #[test]
    fn polled_keys_are_the_bindable_and_the_reserved_ones() {
        let polled: Vec<Key> = Key::polled().collect();
        for name in [
            "ESCAPE", "ENTER", "UP", "DOWN", "DELETE", "INSERT", "F1", "F3", "A", "LMB", "RMB",
            "MMB", "LSHIFT",
        ] {
            assert!(polled.contains(&k(name)), "{name}");
        }
        assert!(Key::all_bindable().all(|key| polled.contains(&key)));
        assert!(
            !polled.contains(&Key(0x05)),
            "the side buttons are not read"
        );
    }

    #[test]
    fn the_menu_text_uses_only_what_the_font_draws() {
        let (mut m, mut p, _) = fresh();
        let ok = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || " ./->|%:".contains(c);
        for profile in [Profile::Basic, Profile::Pc] {
            let mut menu = Menu::new(profile);
            menu.press(&mut m, &mut p, k("F1"));
            for step in 0..TOTAL + 3 {
                for line in menu.lines(&m, &p) {
                    assert!(line.chars().all(ok), "{line}");
                }
                match step % 4 {
                    0 => drop(menu.press(&mut m, &mut p, k("ENTER"))),
                    1 => drop(menu.press(&mut m, &mut p, k("ESCAPE"))),
                    2 => drop(menu.press(&mut m, &mut p, k("INSERT"))),
                    _ => drop(menu.press(&mut m, &mut p, k("DOWN"))),
                };
                if menu.is_capturing() {
                    menu.press(&mut m, &mut p, k("ESCAPE"));
                }
            }
        }
        for key in Key::polled() {
            assert!(key.to_string().chars().all(ok), "{key}");
        }
        for input in PadInput::ALL {
            assert!(input.label().chars().all(ok), "{}", input.label());
        }
    }
}
