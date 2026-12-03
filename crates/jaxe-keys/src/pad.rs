//! Keyboard and mouse to controller: which keys press which controller input. The tables of
//! the game input module (`FALLBACK_BUTTONS`, `PC_BUTTONS` and the stick keys) are the two
//! default [`Profile`]s here; what a player changes is kept as overrides in `pad.txt`.
//!
//! Every key is on at most one input (taking a key from another input moves it). Mouse buttons
//! are keys here too (`LMB`, `RMB`, `MMB`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use crate::Key;

/// A controller input the keyboard and mouse can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PadInput {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Lt,
    Rt,
    L3,
    R3,
    Menu,
    View,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    LookUp,
    LookDown,
    LookLeft,
    LookRight,
}

impl PadInput {
    pub const ALL: [PadInput; 24] = [
        PadInput::A,
        PadInput::B,
        PadInput::X,
        PadInput::Y,
        PadInput::Lb,
        PadInput::Rb,
        PadInput::Lt,
        PadInput::Rt,
        PadInput::L3,
        PadInput::R3,
        PadInput::Menu,
        PadInput::View,
        PadInput::DpadUp,
        PadInput::DpadDown,
        PadInput::DpadLeft,
        PadInput::DpadRight,
        PadInput::MoveUp,
        PadInput::MoveDown,
        PadInput::MoveLeft,
        PadInput::MoveRight,
        PadInput::LookUp,
        PadInput::LookDown,
        PadInput::LookLeft,
        PadInput::LookRight,
    ];
    pub const COUNT: usize = Self::ALL.len();

    /// What the menu calls it: capitals and spaces only.
    pub fn label(self) -> &'static str {
        match self {
            PadInput::A => "A BUTTON",
            PadInput::B => "B BUTTON",
            PadInput::X => "X BUTTON",
            PadInput::Y => "Y BUTTON",
            PadInput::Lb => "LEFT BUMPER",
            PadInput::Rb => "RIGHT BUMPER",
            PadInput::Lt => "LEFT TRIGGER",
            PadInput::Rt => "RIGHT TRIGGER",
            PadInput::L3 => "LEFT STICK CLICK",
            PadInput::R3 => "RIGHT STICK CLICK",
            PadInput::Menu => "MENU BUTTON",
            PadInput::View => "VIEW BUTTON",
            PadInput::DpadUp => "DPAD UP",
            PadInput::DpadDown => "DPAD DOWN",
            PadInput::DpadLeft => "DPAD LEFT",
            PadInput::DpadRight => "DPAD RIGHT",
            PadInput::MoveUp => "MOVE UP",
            PadInput::MoveDown => "MOVE DOWN",
            PadInput::MoveLeft => "MOVE LEFT",
            PadInput::MoveRight => "MOVE RIGHT",
            PadInput::LookUp => "LOOK UP",
            PadInput::LookDown => "LOOK DOWN",
            PadInput::LookLeft => "LOOK LEFT",
            PadInput::LookRight => "LOOK RIGHT",
        }
    }

    fn id(self) -> &'static str {
        match self {
            PadInput::A => "a",
            PadInput::B => "b",
            PadInput::X => "x",
            PadInput::Y => "y",
            PadInput::Lb => "lb",
            PadInput::Rb => "rb",
            PadInput::Lt => "lt",
            PadInput::Rt => "rt",
            PadInput::L3 => "l3",
            PadInput::R3 => "r3",
            PadInput::Menu => "menu",
            PadInput::View => "view",
            PadInput::DpadUp => "dpad-up",
            PadInput::DpadDown => "dpad-down",
            PadInput::DpadLeft => "dpad-left",
            PadInput::DpadRight => "dpad-right",
            PadInput::MoveUp => "move-up",
            PadInput::MoveDown => "move-down",
            PadInput::MoveLeft => "move-left",
            PadInput::MoveRight => "move-right",
            PadInput::LookUp => "look-up",
            PadInput::LookDown => "look-down",
            PadInput::LookLeft => "look-left",
            PadInput::LookRight => "look-right",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|&i| i == self).unwrap_or(0)
    }
}

/// Which default keys there are: the plain keyboard stand-in pad, or the PC layout
/// (`JAXE_KBM_PC=1`, with the mouse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Basic,
    Pc,
}

impl Profile {
    /// `JAXE_KBM_PC` as the game input module reads it (`1`, `true`, `yes`, `on`).
    pub fn from_env() -> Profile {
        match std::env::var("JAXE_KBM_PC") {
            Ok(v)
                if matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                ) =>
            {
                Profile::Pc
            }
            _ => Profile::Basic,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Profile::Basic => "BASIC",
            Profile::Pc => "PC",
        }
    }
}

/// The default keys of an input (virtual-key codes), as the game input tables had them.
fn defaults(profile: Profile, input: PadInput) -> &'static [u8] {
    use PadInput::*;
    match (profile, input) {
        (_, MoveUp) => b"W",
        (_, MoveDown) => b"S",
        (_, MoveLeft) => b"A",
        (_, MoveRight) => b"D",
        (_, LookUp) => b"I",
        (_, LookDown) => b"K",
        (_, LookLeft) => b"J",
        (_, LookRight) => b"L",

        (Profile::Basic, A) => &[0x0D],
        (Profile::Basic, B) => &[0x08],
        (Profile::Basic, X) => b"X",
        (Profile::Basic, Y) => b"Y",
        (Profile::Basic, Lb) => b"Q",
        (Profile::Basic, Rb) => b"E",
        (Profile::Basic, Lt) => b"Z",
        (Profile::Basic, Rt) => b"C",
        (Profile::Basic, L3) => b"F",
        (Profile::Basic, R3) => b"H",
        (Profile::Basic, Menu) => &[0x1B],
        (Profile::Basic, View) => &[0x09],
        (Profile::Basic, DpadUp) => &[0x26],
        (Profile::Basic, DpadDown) => &[0x28],
        (Profile::Basic, DpadLeft) => &[0x25],
        (Profile::Basic, DpadRight) => &[0x27],

        (Profile::Pc, A) => &[0xA0, 0xA1, 0x0D],
        (Profile::Pc, B) => &[b'R', 0x08],
        (Profile::Pc, X) => &[0x20, b'X'],
        (Profile::Pc, Y) => b"F",
        (Profile::Pc, Lb) => &[0x09],
        (Profile::Pc, Rb) => b"Q",
        (Profile::Pc, Lt) => &[0x02],
        (Profile::Pc, Rt) => &[0x01],
        (Profile::Pc, L3) => &[0xA2, 0xA3],
        (Profile::Pc, R3) => &[b'C', 0x14, b'H', 0x04],
        (Profile::Pc, Menu) => &[0x1B, b'P'],
        (Profile::Pc, View) => b"V",
        (Profile::Pc, DpadUp) => &[0x26, b'M'],
        (Profile::Pc, DpadDown) => &[0x28, b'Z'],
        (Profile::Pc, DpadLeft) => &[0x25, b'G'],
        (Profile::Pc, DpadRight) => &[b'E', 0x27],
    }
}

/// A key without a name cannot be written to the file, so it cannot be bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoName;

/// What a player changed: for each input, the keys it has now, or nothing if it keeps the defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PadBindings {
    over: Vec<Option<Vec<Key>>>,
}

impl Default for PadBindings {
    fn default() -> Self {
        PadBindings {
            over: vec![None; PadInput::COUNT],
        }
    }
}

impl PadBindings {
    /// The keys of an input now.
    pub fn keys(&self, input: PadInput, profile: Profile) -> Vec<Key> {
        match &self.over[input.index()] {
            Some(list) => list.clone(),
            None => defaults(profile, input)
                .iter()
                .map(|&code| Key(code))
                .collect(),
        }
    }

    /// Which input a key presses.
    pub fn input_of(&self, key: Key, profile: Profile) -> Option<PadInput> {
        PadInput::ALL
            .into_iter()
            .find(|&i| self.keys(i, profile).contains(&key))
    }

    /// The inputs pressed, when `down` says which keys are held.
    pub fn pressed(&self, profile: Profile, down: impl Fn(Key) -> bool) -> Vec<PadInput> {
        PadInput::ALL
            .into_iter()
            .filter(|&i| self.keys(i, profile).into_iter().any(&down))
            .collect()
    }

    /// Takes the key off whichever other input has it; which one that was.
    fn take_away(&mut self, key: Key, except: PadInput, profile: Profile) -> Option<PadInput> {
        let mut from = None;
        for input in PadInput::ALL {
            if input == except {
                continue;
            }
            let mut list = self.keys(input, profile);
            if let Some(at) = list.iter().position(|&k| k == key) {
                list.remove(at);
                self.over[input.index()] = Some(list);
                from = Some(input);
            }
        }
        from
    }

    /// Makes `key` the only key of `input`; returns the input it was taken from, if any.
    pub fn set(
        &mut self,
        input: PadInput,
        key: Key,
        profile: Profile,
    ) -> Result<Option<PadInput>, NoName> {
        if key.name().is_none() {
            return Err(NoName);
        }
        let from = self.take_away(key, input, profile);
        self.over[input.index()] = Some(vec![key]);
        Ok(from)
    }

    /// Gives `input` one more key.
    pub fn add(
        &mut self,
        input: PadInput,
        key: Key,
        profile: Profile,
    ) -> Result<Option<PadInput>, NoName> {
        if key.name().is_none() {
            return Err(NoName);
        }
        let from = self.take_away(key, input, profile);
        let mut list = self.keys(input, profile);
        if !list.contains(&key) {
            list.push(key);
        }
        self.over[input.index()] = Some(list);
        Ok(from)
    }

    /// Back to its default keys (taking them from any input that has them now); which input
    /// lost one, if any.
    pub fn reset(&mut self, input: PadInput, profile: Profile) -> Option<PadInput> {
        let mut lost = None;
        for &code in defaults(profile, input) {
            if let Some(from) = self.take_away(Key(code), input, profile) {
                lost = Some(from);
            }
        }
        self.over[input.index()] = None;
        lost
    }

    /// The file's text: a `pad.name = KEY KEY` line for each input that was changed.
    pub fn to_text(&self) -> String {
        let mut out = String::from(
            "# jaxe keyboard and mouse to controller (change them with F1 in the game, or here).\n\
             # Only what was changed is listed; `none` leaves an input without keys.\n\
             # Names: A-Z, 0-9, F1-F24, NUM0-NUM9, SPACE, TAB, LSHIFT, LCTRL, LMB, RMB, MMB, ...\n",
        );
        for input in PadInput::ALL {
            if let Some(list) = &self.over[input.index()] {
                let names: Vec<String> = list.iter().map(Key::to_string).collect();
                let value = if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(" ")
                };
                out.push_str(&format!("pad.{} = {value}\n", input.id()));
            }
        }
        out
    }

    /// Reads the text of a file. A line that is not understood is left out; a list without a
    /// single key that is understood is left out too (it does not unbind the input).
    pub fn parse(text: &str) -> PadBindings {
        let mut out = PadBindings::default();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let Some(input) = name
                .strip_prefix("pad.")
                .and_then(|id| PadInput::ALL.into_iter().find(|i| i.id() == id))
            else {
                continue;
            };
            if value.trim().eq_ignore_ascii_case("none") {
                out.over[input.index()] = Some(Vec::new());
                continue;
            }
            let mut list = Vec::new();
            for key in value.split_whitespace().filter_map(Key::from_name) {
                if !list.contains(&key) {
                    list.push(key);
                }
            }
            if !list.is_empty() {
                out.over[input.index()] = Some(list);
            }
        }
        out
    }

    /// Where it is kept: `%LOCALAPPDATA%\jaxe\pad.txt`.
    pub fn default_path() -> Option<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("jaxe").join("pad.txt"))
    }

    pub fn load(path: &Path) -> PadBindings {
        std::fs::read_to_string(path)
            .map(|t| PadBindings::parse(&t))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_text())
    }
}

static SHARED: RwLock<Option<Arc<PadBindings>>> = RwLock::new(None);
static SUSPENDED: AtomicBool = AtomicBool::new(false);

/// The bindings in use: those published by the menu, or else those in the file (read once).
pub fn shared() -> Arc<PadBindings> {
    if let Some(b) = SHARED.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return b.clone();
    }
    let mut slot = SHARED.write().unwrap_or_else(|e| e.into_inner());
    slot.get_or_insert_with(|| {
        Arc::new(
            PadBindings::default_path()
                .map(|p| PadBindings::load(&p))
                .unwrap_or_default(),
        )
    })
    .clone()
}

/// Makes these the bindings in use.
pub fn publish(bindings: &PadBindings) {
    *SHARED.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(bindings.clone()));
}

/// While the F1 menu is open the keyboard and mouse press nothing on the controller, so that
/// the keys that move around the menu do not also play the game.
pub fn suspend(on: bool) {
    SUSPENDED.store(on, Ordering::Relaxed);
}

pub fn suspended() -> bool {
    SUSPENDED.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(name: &str) -> Key {
        Key::from_name(name).unwrap()
    }

    #[test]
    fn the_defaults_never_give_a_key_to_two_inputs() {
        for profile in [Profile::Basic, Profile::Pc] {
            let b = PadBindings::default();
            let mut seen = Vec::new();
            for input in PadInput::ALL {
                for key in b.keys(input, profile) {
                    assert!(key.name().is_some(), "{key:?}");
                    assert!(!seen.contains(&key), "{profile:?}: {key} twice");
                    seen.push(key);
                }
            }
        }
    }

    #[test]
    fn the_defaults_are_the_tables_of_the_input_module() {
        let b = PadBindings::default();
        // A few from each table, as the game input module's tables read.
        assert_eq!(b.input_of(k("ENTER"), Profile::Basic), Some(PadInput::A));
        assert_eq!(b.input_of(k("Z"), Profile::Basic), Some(PadInput::Lt));
        assert_eq!(b.input_of(k("C"), Profile::Basic), Some(PadInput::Rt));
        assert_eq!(b.input_of(k("LSHIFT"), Profile::Pc), Some(PadInput::A));
        assert_eq!(b.input_of(k("SPACE"), Profile::Pc), Some(PadInput::X));
        assert_eq!(b.input_of(k("LMB"), Profile::Pc), Some(PadInput::Rt));
        assert_eq!(b.input_of(k("RMB"), Profile::Pc), Some(PadInput::Lt));
        assert_eq!(b.input_of(k("MMB"), Profile::Pc), Some(PadInput::R3));
        assert_eq!(b.input_of(k("W"), Profile::Pc), Some(PadInput::MoveUp));
        assert_eq!(
            b.input_of(k("L"), Profile::Basic),
            Some(PadInput::LookRight)
        );
        assert_eq!(b.input_of(k("Z"), Profile::Pc), Some(PadInput::DpadDown));
        // The basic table has 14 buttons, the PC table 26 entries (the mouse ones are not keys there).
        let basic = PadInput::ALL
            .into_iter()
            .filter(|i| !matches!(i, PadInput::Lt | PadInput::Rt))
            .filter(|i| {
                !format!("{i:?}").starts_with("Move") && !format!("{i:?}").starts_with("Look")
            })
            .map(|i| b.keys(i, Profile::Basic).len())
            .sum::<usize>();
        assert_eq!(basic, 14);
        let pc: usize = PadInput::ALL
            .into_iter()
            .filter(|i| !matches!(i, PadInput::Lt | PadInput::Rt))
            .filter(|i| {
                !format!("{i:?}").starts_with("Move") && !format!("{i:?}").starts_with("Look")
            })
            .map(|i| b.keys(i, Profile::Pc).iter().filter(|k| k.0 > 0x07).count())
            .sum();
        assert_eq!(pc, 26);
    }

    #[test]
    fn the_defaults_equal_the_old_tables_entry_for_entry() {
        use PadInput::*;
        // `FALLBACK_BUTTONS` and `PC_BUTTONS` of the game input module before the bindings.
        let basic: [(u8, PadInput); 14] = [
            (0x1B, Menu),
            (0x09, View),
            (0x0D, A),
            (0x08, B),
            (b'X', X),
            (b'Y', Y),
            (0x26, DpadUp),
            (0x28, DpadDown),
            (0x25, DpadLeft),
            (0x27, DpadRight),
            (b'Q', Lb),
            (b'E', Rb),
            (b'F', L3),
            (b'H', R3),
        ];
        let pc: [(u8, PadInput); 26] = [
            (0x1B, Menu),
            (b'P', Menu),
            (b'V', View),
            (0xA0, A),
            (0xA1, A),
            (0x0D, A),
            (0x20, X),
            (b'X', X),
            (b'R', B),
            (0x08, B),
            (b'F', Y),
            (0x09, Lb),
            (b'Q', Rb),
            (0xA2, L3),
            (0xA3, L3),
            (b'C', R3),
            (0x14, R3),
            (b'H', R3),
            (b'E', DpadRight),
            (0x27, DpadRight),
            (0x26, DpadUp),
            (b'M', DpadUp),
            (0x28, DpadDown),
            (b'Z', DpadDown),
            (0x25, DpadLeft),
            (b'G', DpadLeft),
        ];
        let b = PadBindings::default();
        for (vk, input) in basic {
            assert_eq!(b.input_of(Key(vk), Profile::Basic), Some(input), "basic {vk:#x}");
        }
        for (vk, input) in pc {
            assert_eq!(b.input_of(Key(vk), Profile::Pc), Some(input), "pc {vk:#x}");
        }
        // The sticks and the old triggers, and nothing else a key can press.
        for (name, input) in [("W", MoveUp), ("S", MoveDown), ("A", MoveLeft), ("D", MoveRight)] {
            for profile in [Profile::Basic, Profile::Pc] {
                assert_eq!(b.input_of(k(name), profile), Some(input));
            }
        }
        for (name, input) in [("I", LookUp), ("K", LookDown), ("J", LookLeft), ("L", LookRight)] {
            assert_eq!(b.input_of(k(name), Profile::Pc), Some(input));
        }
        assert_eq!(b.input_of(k("Z"), Profile::Basic), Some(Lt));
        assert_eq!(b.input_of(k("C"), Profile::Basic), Some(Rt));
        let keys_of = |p: Profile| -> usize {
            PadInput::ALL.iter().map(|&i| b.keys(i, p).iter().filter(|k| k.0 > 0x07).count()).sum()
        };
        assert_eq!(keys_of(Profile::Basic), 14 + 8 + 2);
        assert_eq!(keys_of(Profile::Pc), 26 + 8);
    }

    #[test]
    fn setting_a_key_takes_it_from_whoever_had_it() {
        let mut b = PadBindings::default();
        let p = Profile::Basic;
        // Z is the left trigger; give it to A.
        assert_eq!(b.set(PadInput::A, k("Z"), p), Ok(Some(PadInput::Lt)));
        assert_eq!(b.keys(PadInput::A, p), vec![k("Z")]);
        assert_eq!(b.keys(PadInput::Lt, p), vec![]);
        assert_eq!(b.input_of(k("Z"), p), Some(PadInput::A));
        assert_eq!(b.input_of(k("ENTER"), p), None, "A gave up its old key");
        assert_eq!(b.set(PadInput::A, Key(0xE8), p), Err(NoName));
    }

    #[test]
    fn adding_a_key_keeps_the_others() {
        let mut b = PadBindings::default();
        let p = Profile::Pc;
        assert_eq!(b.add(PadInput::A, k("F"), p), Ok(Some(PadInput::Y)));
        assert_eq!(
            b.keys(PadInput::A, p),
            vec![k("LSHIFT"), k("RSHIFT"), k("ENTER"), k("F")]
        );
        assert_eq!(b.add(PadInput::A, k("F"), p), Ok(None));
        assert_eq!(b.keys(PadInput::A, p).len(), 4, "no key twice");
    }

    #[test]
    fn reset_brings_the_defaults_back_and_takes_them_from_others() {
        let mut b = PadBindings::default();
        let p = Profile::Basic;
        b.set(PadInput::A, k("Z"), p).unwrap();
        b.set(PadInput::B, k("ENTER"), p).unwrap();
        assert_eq!(b.reset(PadInput::A, p), Some(PadInput::B));
        assert_eq!(b.keys(PadInput::A, p), vec![k("ENTER")]);
        assert_eq!(b.input_of(k("ENTER"), p), Some(PadInput::A));
        b.reset(PadInput::B, p);
        b.reset(PadInput::Lt, p);
        for input in PadInput::ALL {
            b.reset(input, p);
        }
        assert_eq!(b, PadBindings::default());
    }

    #[test]
    fn pressed_follows_the_keys_held() {
        let mut b = PadBindings::default();
        let p = Profile::Basic;
        let held =
            |names: &'static [&'static str]| move |key: Key| names.iter().any(|n| k(n) == key);
        assert_eq!(
            b.pressed(p, held(&["W", "D", "Z"])),
            vec![PadInput::Lt, PadInput::MoveUp, PadInput::MoveRight]
        );
        b.set(PadInput::Rt, k("SPACE"), p).unwrap();
        assert_eq!(b.pressed(p, held(&["SPACE"])), vec![PadInput::Rt]);
        assert_eq!(b.pressed(p, held(&["C"])), vec![]);
    }

    #[test]
    fn text_round_trips_and_bad_lines_are_ignored() {
        let mut b = PadBindings::default();
        let p = Profile::Pc;
        b.set(PadInput::A, k("F5"), p).unwrap();
        b.add(PadInput::B, k("LCTRL"), p).unwrap();
        b.set(PadInput::Menu, k("TAB"), p).unwrap();
        b.over[PadInput::View.index()] = Some(Vec::new());
        let text = b.to_text();
        assert!(text.contains("pad.view = none"));
        assert_eq!(PadBindings::parse(&text), b);
        assert_eq!(
            PadBindings::parse(&PadBindings::default().to_text()),
            PadBindings::default()
        );

        let messy = "# c\npad.a = f6 nonsense # x\npad.nothing = F1\npad.b = junk only\nno equals\npad.x = none\nA = F2\n";
        let m = PadBindings::parse(messy);
        assert_eq!(m.keys(PadInput::A, p), vec![k("F6")]);
        assert_eq!(
            m.keys(PadInput::B, p),
            PadBindings::default().keys(PadInput::B, p),
            "junk does not unbind"
        );
        assert_eq!(m.keys(PadInput::X, p), vec![]);
    }

    #[test]
    fn the_file_is_saved_and_loaded() {
        let dir = std::env::temp_dir().join(format!("jaxe-pad-test-{}", std::process::id()));
        let path = dir.join("sub").join("pad.txt");
        let mut b = PadBindings::default();
        b.set(PadInput::Y, k("T"), Profile::Basic).unwrap();
        b.save(&path).unwrap();
        assert_eq!(PadBindings::load(&path), b);
        assert_eq!(
            PadBindings::load(&dir.join("missing.txt")),
            PadBindings::default()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_published_is_what_is_shared() {
        let mut b = PadBindings::default();
        b.set(PadInput::A, k("F9"), Profile::Basic).unwrap();
        publish(&b);
        assert_eq!(*shared(), b);
        suspend(true);
        assert!(suspended());
        suspend(false);
        assert!(!suspended());
    }
}
