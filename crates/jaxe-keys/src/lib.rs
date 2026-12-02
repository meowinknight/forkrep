//! Key bindings for jaxe's in-game windows, and the state machine of the F1 menu that shows and
//! changes them. No Windows calls here: keys are Windows virtual-key codes (`VK_*`) as plain
//! numbers, so it all runs, and is tested, anywhere. The panel module polls the keyboard and
//! paints [`Menu::lines`]; it calls [`Menu::press`] with each key that went down.
//!
//! The bindings are kept in a small text file (see [`Keymap::to_text`]).

use std::fmt;
use std::path::{Path, PathBuf};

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
    (0x08, "BACKSPACE"),
    (0x09, "TAB"),
    (0x0D, "ENTER"),
    (0x13, "PAUSE"),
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
        [ESCAPE, ENTER, UP, DOWN, DELETE].contains(&self)
    }

    /// Whether it can be bound to an action.
    pub fn bindable(self) -> bool {
        !self.reserved() && self.name().is_some()
    }

    /// Every key that can be bound, for polling while one is being chosen.
    pub fn all_bindable() -> impl Iterator<Item = Key> {
        (1u8..=254).map(Key).filter(|k| k.bindable())
    }

    /// Every key the open menu looks at: those that can be bound and those it needs itself.
    /// (Mouse buttons and the like have no name and are left out.)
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
    /// Waiting for the key the selected action is to have.
    Capturing,
}

/// What a key press asks of the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    /// Show or hide the stats panel.
    TogglePanel,
    /// The bindings changed: save them.
    Changed,
}

/// A line of the menu: an action and its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub selected: bool,
    /// Waiting for the key to give it.
    pub capturing: bool,
    pub label: &'static str,
    pub key: String,
}

/// What the menu shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub title: &'static str,
    pub rows: Vec<Row>,
    /// What the last press did; empty if nothing to say.
    pub status: String,
    pub footer: &'static str,
}

/// The F1 menu: the key bindings, one selected, changed by pressing the new key.
#[derive(Clone, Debug)]
pub struct Menu {
    state: State,
    selected: usize,
    status: String,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            state: State::Closed,
            selected: 0,
            status: String::new(),
        }
    }
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.state != State::Closed
    }

    /// Whether the next key is to become a binding. Then every bindable key is polled, not
    /// only those already bound.
    pub fn is_capturing(&self) -> bool {
        self.state == State::Capturing
    }

    fn selected_action(&self) -> Action {
        Action::ALL[self.selected.min(Action::ALL.len() - 1)]
    }

    /// A key went down (once per press, as the panel finds it).
    pub fn press(&mut self, map: &mut Keymap, key: Key) -> Effect {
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
            State::Browsing => {
                if key == ESCAPE || key == map.get(Action::Menu) {
                    self.state = State::Closed;
                    Effect::None
                } else if key == map.get(Action::Panel) {
                    Effect::TogglePanel
                } else if key == UP {
                    self.selected = (self.selected + Action::ALL.len() - 1) % Action::ALL.len();
                    self.status.clear();
                    Effect::None
                } else if key == DOWN {
                    self.selected = (self.selected + 1) % Action::ALL.len();
                    self.status.clear();
                    Effect::None
                } else if key == ENTER {
                    self.state = State::Capturing;
                    self.status.clear();
                    Effect::None
                } else if key == DELETE {
                    let action = self.selected_action();
                    self.status = match map.reset(action) {
                        Some(other) => {
                            format!("RESET. {} SWAPPED TO {}", other.short(), map.get(other))
                        }
                        None => "RESET TO DEFAULT".to_owned(),
                    };
                    Effect::Changed
                } else {
                    Effect::None
                }
            }
            State::Capturing => {
                if key == ESCAPE {
                    self.state = State::Browsing;
                    self.status = "CANCELLED".to_owned();
                    return Effect::None;
                }
                match map.set(self.selected_action(), key) {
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
                        self.status = "THAT KEY IS RESERVED. TRY ANOTHER".to_owned();
                        Effect::None
                    }
                }
            }
        }
    }

    /// What the menu shows now, as the panel paints it. All text is only what the panel's font
    /// draws (capitals, digits, space and `. / - > | % :`).
    pub fn view(&self, map: &Keymap) -> View {
        let rows = Action::ALL
            .into_iter()
            .enumerate()
            .map(|(i, a)| {
                let capturing = i == self.selected && self.is_capturing();
                Row {
                    selected: i == self.selected,
                    capturing,
                    label: a.label(),
                    key: if capturing {
                        "PRESS A KEY".to_owned()
                    } else {
                        map.get(a).to_string()
                    },
                }
            })
            .collect();
        View {
            title: "KEY BINDINGS",
            rows,
            status: self.status.clone(),
            footer: if self.is_capturing() {
                "ESC CANCELS"
            } else {
                "UP/DOWN MOVE  ENTER CHANGE  DELETE RESET  ESC CLOSE"
            },
        }
    }

    /// [`Menu::view`] as lines of text.
    pub fn lines(&self, map: &Keymap) -> Vec<String> {
        let v = self.view(map);
        let mut out = vec![v.title.to_owned(), String::new()];
        for r in &v.rows {
            out.push(format!(
                "{} {:<18}{}",
                if r.selected { ">" } else { " " },
                r.label,
                r.key
            ));
        }
        out.push(String::new());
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

    #[test]
    fn closed_menu_opens_on_its_key_and_toggles_the_panel() {
        let (mut m, mut menu) = (Keymap::default(), Menu::default());
        assert_eq!(menu.press(&mut m, k("A")), Effect::None);
        assert!(!menu.is_open());
        assert_eq!(menu.press(&mut m, k("F3")), Effect::TogglePanel);
        assert_eq!(menu.press(&mut m, k("F1")), Effect::None);
        assert!(menu.is_open());
        assert_eq!(menu.press(&mut m, k("ESCAPE")), Effect::None);
        assert!(!menu.is_open());
    }

    #[test]
    fn changing_a_binding_in_the_menu() {
        let (mut m, mut menu) = (Keymap::default(), Menu::default());
        menu.press(&mut m, k("F1")); // open, "open this menu" selected
        menu.press(&mut m, k("DOWN")); // "show stats panel"
        assert_eq!(menu.press(&mut m, k("ENTER")), Effect::None);
        assert!(menu.is_capturing());
        // A reserved key is refused and it keeps waiting.
        assert_eq!(menu.press(&mut m, k("DELETE")), Effect::None);
        assert!(menu.is_capturing());
        assert_eq!(menu.press(&mut m, k("F6")), Effect::Changed);
        assert!(!menu.is_capturing());
        assert_eq!(m.get(Action::Panel), k("F6"));
        // The new key now works, the old one does not.
        menu.press(&mut m, k("ESCAPE"));
        assert_eq!(menu.press(&mut m, k("F3")), Effect::None);
        assert_eq!(menu.press(&mut m, k("F6")), Effect::TogglePanel);
    }

    #[test]
    fn escape_cancels_and_delete_resets_and_a_taken_key_swaps() {
        let (mut m, mut menu) = (Keymap::default(), Menu::default());
        menu.press(&mut m, k("F1"));
        menu.press(&mut m, k("ENTER"));
        assert_eq!(menu.press(&mut m, k("ESCAPE")), Effect::None);
        assert!(menu.is_open() && !menu.is_capturing());
        assert_eq!(m, Keymap::default());
        // Give "open this menu" F3: the panel gets F1.
        menu.press(&mut m, k("ENTER"));
        assert_eq!(menu.press(&mut m, k("F3")), Effect::Changed);
        assert_eq!(
            (m.get(Action::Menu), m.get(Action::Panel)),
            (k("F3"), k("F1"))
        );
        assert!(menu.lines(&m).iter().any(|l| l.contains("SWAPPED")));
        // Delete puts the selected one back.
        assert_eq!(menu.press(&mut m, k("DELETE")), Effect::Changed);
        assert_eq!(m, Keymap::default());
    }

    #[test]
    fn polled_keys_are_the_bindable_and_the_reserved_ones() {
        let polled: Vec<Key> = Key::polled().collect();
        for name in ["ESCAPE", "ENTER", "UP", "DOWN", "DELETE", "F1", "F3", "A"] {
            assert!(polled.contains(&k(name)), "{name}");
        }
        assert!(Key::all_bindable().all(|key| polled.contains(&key)));
        assert!(!polled.contains(&Key(0x01)), "the mouse is not polled");
    }

    #[test]
    fn the_view_follows_the_selection_and_the_capture() {
        let (mut m, mut menu) = (Keymap::default(), Menu::default());
        menu.press(&mut m, k("F1"));
        let v = menu.view(&m);
        assert_eq!(
            v.rows.iter().map(|r| r.selected).collect::<Vec<_>>(),
            [true, false]
        );
        assert_eq!(v.rows[0].key, "F1");
        menu.press(&mut m, k("ENTER"));
        let v = menu.view(&m);
        assert!(v.rows[0].capturing);
        assert_eq!(v.rows[0].key, "PRESS A KEY");
        assert_eq!(v.footer, "ESC CANCELS");
    }

    #[test]
    fn the_menu_text_uses_only_what_the_font_draws() {
        let (mut m, mut menu) = (Keymap::default(), Menu::default());
        let ok = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || " ./->|%:".contains(c);
        menu.press(&mut m, k("F1"));
        for state in 0..3 {
            for line in menu.lines(&m) {
                assert!(line.chars().all(ok), "{line}");
            }
            match state {
                0 => drop(menu.press(&mut m, k("ENTER"))),
                _ => drop(menu.press(&mut m, k("DELETE"))),
            };
        }
        for key in Key::all_bindable() {
            assert!(key.to_string().chars().all(ok), "{key}");
        }
    }
}
