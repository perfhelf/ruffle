use anyhow::{anyhow, Error};
use clap::ValueEnum;
use ruffle_core::events::{
    KeyDescriptor, KeyLocation, LogicalKey, NamedKey as RuffleNamedKey, PhysicalKey,
};
use ruffle_core::PlayerEvent;
use std::collections::{HashMap, HashSet};
use std::fmt;
use winit::event::{ElementState, KeyEvent};

/// Named Flash/keyboard key identifiers shared by CLI flags (`-B`, `-K`),
/// preference persistence (`[key_mappings]`), and the Preferences UI.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, clap::ValueEnum)]
pub enum NamedKeyCode {
    Unknown = 0,
    MouseLeft = 1,
    MouseRight = 2,
    MouseMiddle = 4,
    Backspace = 8,
    Tab = 9,
    Return = 13,
    Command = 15,
    Shift = 16,
    Control = 17,
    Alt = 18,
    Pause = 19,
    CapsLock = 20,
    Numpad = 21,
    Escape = 27,
    Space = 32,
    PgUp = 33,
    PgDown = 34,
    End = 35,
    Home = 36,
    Left = 37,
    Up = 38,
    Right = 39,
    Down = 40,
    Insert = 45,
    Delete = 46,
    Key0 = 48,
    Key1 = 49,
    Key2 = 50,
    Key3 = 51,
    Key4 = 52,
    Key5 = 53,
    Key6 = 54,
    Key7 = 55,
    Key8 = 56,
    Key9 = 57,
    A = 65,
    B = 66,
    C = 67,
    D = 68,
    E = 69,
    F = 70,
    G = 71,
    H = 72,
    I = 73,
    J = 74,
    K = 75,
    L = 76,
    M = 77,
    N = 78,
    O = 79,
    P = 80,
    Q = 81,
    R = 82,
    S = 83,
    T = 84,
    U = 85,
    V = 86,
    W = 87,
    X = 88,
    Y = 89,
    Z = 90,
    Numpad0 = 96,
    Numpad1 = 97,
    Numpad2 = 98,
    Numpad3 = 99,
    Numpad4 = 100,
    Numpad5 = 101,
    Numpad6 = 102,
    Numpad7 = 103,
    Numpad8 = 104,
    Numpad9 = 105,
    Multiply = 106,
    Plus = 107,
    NumpadEnter = 108,
    NumpadMinus = 109,
    NumpadPeriod = 110,
    NumpadSlash = 111,
    F1 = 112,
    F2 = 113,
    F3 = 114,
    F4 = 115,
    F5 = 116,
    F6 = 117,
    F7 = 118,
    F8 = 119,
    F9 = 120,
    F10 = 121,
    F11 = 122,
    F12 = 123,
    F13 = 124,
    F14 = 125,
    F15 = 126,
    F16 = 127,
    F17 = 128,
    F18 = 129,
    F19 = 130,
    F20 = 131,
    F21 = 132,
    F22 = 133,
    F23 = 134,
    F24 = 135,
    NumLock = 144,
    ScrollLock = 145,
    Semicolon = 186,
    Equals = 187,
    Comma = 188,
    Minus = 189,
    Period = 190,
    Slash = 191,
    Grave = 192,
    LBracket = 219,
    Backslash = 220,
    RBracket = 221,
    Apostrophe = 222,
}

impl NamedKeyCode {
    /// Canonical lowercase CLI/TOML name (e.g. `left`, `a`, `space`).
    pub fn as_str(self) -> String {
        self.to_possible_value()
            .expect("Must have a PossibleValue")
            .get_name()
            .to_owned()
    }

    /// Short human-readable label for UI display.
    pub fn display_label(self) -> String {
        match self {
            Self::Up => "↑ (Up)".into(),
            Self::Down => "↓ (Down)".into(),
            Self::Left => "← (Left)".into(),
            Self::Right => "→ (Right)".into(),
            Self::Return => "Enter".into(),
            Self::Space => "Space".into(),
            Self::Key0 => "0".into(),
            Self::Key1 => "1".into(),
            Self::Key2 => "2".into(),
            Self::Key3 => "3".into(),
            Self::Key4 => "4".into(),
            Self::Key5 => "5".into(),
            Self::Key6 => "6".into(),
            Self::Key7 => "7".into(),
            Self::Key8 => "8".into(),
            Self::Key9 => "9".into(),
            _ => self.as_str().to_ascii_uppercase(),
        }
    }

    /// Keyboard keys suitable for remapping UI dropdowns (excludes mouse/unknown).
    pub fn mappable_keys() -> &'static [Self] {
        &[
            Self::Up,
            Self::Down,
            Self::Left,
            Self::Right,
            Self::W,
            Self::S,
            Self::A,
            Self::D,
            Self::U,
            Self::I,
            Self::O,
            Self::J,
            Self::K,
            Self::L,
            Self::Z,
            Self::X,
            Self::C,
            Self::V,
            Self::B,
            Self::E,
            Self::F,
            Self::G,
            Self::H,
            Self::M,
            Self::N,
            Self::P,
            Self::Q,
            Self::R,
            Self::T,
            Self::Y,
            Self::Space,
            Self::Return,
            Self::Shift,
            Self::Control,
            Self::Alt,
            Self::Tab,
            Self::Backspace,
            Self::Escape,
            Self::Key0,
            Self::Key1,
            Self::Key2,
            Self::Key3,
            Self::Key4,
            Self::Key5,
            Self::Key6,
            Self::Key7,
            Self::Key8,
            Self::Key9,
        ]
    }

    pub fn to_key_descriptor(self) -> Option<KeyDescriptor> {
        let (physical_key, logical_key, key_location) = match self {
            Self::Backspace => (
                PhysicalKey::Backspace,
                LogicalKey::Named(RuffleNamedKey::Backspace),
                KeyLocation::Standard,
            ),
            Self::Tab => (
                PhysicalKey::Tab,
                LogicalKey::Named(RuffleNamedKey::Tab),
                KeyLocation::Standard,
            ),
            Self::Return => (
                PhysicalKey::Enter,
                LogicalKey::Named(RuffleNamedKey::Enter),
                KeyLocation::Standard,
            ),
            Self::Command => (
                PhysicalKey::SuperLeft,
                LogicalKey::Named(RuffleNamedKey::Super),
                KeyLocation::Left,
            ),
            Self::Shift => (
                PhysicalKey::ShiftLeft,
                LogicalKey::Named(RuffleNamedKey::Shift),
                KeyLocation::Left,
            ),
            Self::Control => (
                PhysicalKey::ControlLeft,
                LogicalKey::Named(RuffleNamedKey::Control),
                KeyLocation::Left,
            ),
            Self::Alt => (
                PhysicalKey::AltLeft,
                LogicalKey::Named(RuffleNamedKey::Alt),
                KeyLocation::Left,
            ),
            Self::Pause => (
                PhysicalKey::Pause,
                LogicalKey::Named(RuffleNamedKey::Pause),
                KeyLocation::Standard,
            ),
            Self::CapsLock => (
                PhysicalKey::CapsLock,
                LogicalKey::Named(RuffleNamedKey::CapsLock),
                KeyLocation::Standard,
            ),
            Self::Escape => (
                PhysicalKey::Escape,
                LogicalKey::Named(RuffleNamedKey::Escape),
                KeyLocation::Standard,
            ),
            Self::Space => (
                PhysicalKey::Space,
                LogicalKey::Character(' '),
                KeyLocation::Standard,
            ),
            Self::PgUp => (
                PhysicalKey::PageUp,
                LogicalKey::Named(RuffleNamedKey::PageUp),
                KeyLocation::Standard,
            ),
            Self::PgDown => (
                PhysicalKey::PageDown,
                LogicalKey::Named(RuffleNamedKey::PageDown),
                KeyLocation::Standard,
            ),
            Self::End => (
                PhysicalKey::End,
                LogicalKey::Named(RuffleNamedKey::End),
                KeyLocation::Standard,
            ),
            Self::Home => (
                PhysicalKey::Home,
                LogicalKey::Named(RuffleNamedKey::Home),
                KeyLocation::Standard,
            ),
            Self::Left => (
                PhysicalKey::ArrowLeft,
                LogicalKey::Named(RuffleNamedKey::ArrowLeft),
                KeyLocation::Standard,
            ),
            Self::Up => (
                PhysicalKey::ArrowUp,
                LogicalKey::Named(RuffleNamedKey::ArrowUp),
                KeyLocation::Standard,
            ),
            Self::Right => (
                PhysicalKey::ArrowRight,
                LogicalKey::Named(RuffleNamedKey::ArrowRight),
                KeyLocation::Standard,
            ),
            Self::Down => (
                PhysicalKey::ArrowDown,
                LogicalKey::Named(RuffleNamedKey::ArrowDown),
                KeyLocation::Standard,
            ),
            Self::Insert => (
                PhysicalKey::Insert,
                LogicalKey::Named(RuffleNamedKey::Insert),
                KeyLocation::Standard,
            ),
            Self::Delete => (
                PhysicalKey::Delete,
                LogicalKey::Named(RuffleNamedKey::Delete),
                KeyLocation::Standard,
            ),
            Self::Key0 => (
                PhysicalKey::Digit0,
                LogicalKey::Character('0'),
                KeyLocation::Standard,
            ),
            Self::Key1 => (
                PhysicalKey::Digit1,
                LogicalKey::Character('1'),
                KeyLocation::Standard,
            ),
            Self::Key2 => (
                PhysicalKey::Digit2,
                LogicalKey::Character('2'),
                KeyLocation::Standard,
            ),
            Self::Key3 => (
                PhysicalKey::Digit3,
                LogicalKey::Character('3'),
                KeyLocation::Standard,
            ),
            Self::Key4 => (
                PhysicalKey::Digit4,
                LogicalKey::Character('4'),
                KeyLocation::Standard,
            ),
            Self::Key5 => (
                PhysicalKey::Digit5,
                LogicalKey::Character('5'),
                KeyLocation::Standard,
            ),
            Self::Key6 => (
                PhysicalKey::Digit6,
                LogicalKey::Character('6'),
                KeyLocation::Standard,
            ),
            Self::Key7 => (
                PhysicalKey::Digit7,
                LogicalKey::Character('7'),
                KeyLocation::Standard,
            ),
            Self::Key8 => (
                PhysicalKey::Digit8,
                LogicalKey::Character('8'),
                KeyLocation::Standard,
            ),
            Self::Key9 => (
                PhysicalKey::Digit9,
                LogicalKey::Character('9'),
                KeyLocation::Standard,
            ),
            Self::A => (
                PhysicalKey::KeyA,
                LogicalKey::Character('a'),
                KeyLocation::Standard,
            ),
            Self::B => (
                PhysicalKey::KeyB,
                LogicalKey::Character('b'),
                KeyLocation::Standard,
            ),
            Self::C => (
                PhysicalKey::KeyC,
                LogicalKey::Character('c'),
                KeyLocation::Standard,
            ),
            Self::D => (
                PhysicalKey::KeyD,
                LogicalKey::Character('d'),
                KeyLocation::Standard,
            ),
            Self::E => (
                PhysicalKey::KeyE,
                LogicalKey::Character('e'),
                KeyLocation::Standard,
            ),
            Self::F => (
                PhysicalKey::KeyF,
                LogicalKey::Character('f'),
                KeyLocation::Standard,
            ),
            Self::G => (
                PhysicalKey::KeyG,
                LogicalKey::Character('g'),
                KeyLocation::Standard,
            ),
            Self::H => (
                PhysicalKey::KeyH,
                LogicalKey::Character('h'),
                KeyLocation::Standard,
            ),
            Self::I => (
                PhysicalKey::KeyI,
                LogicalKey::Character('i'),
                KeyLocation::Standard,
            ),
            Self::J => (
                PhysicalKey::KeyJ,
                LogicalKey::Character('j'),
                KeyLocation::Standard,
            ),
            Self::K => (
                PhysicalKey::KeyK,
                LogicalKey::Character('k'),
                KeyLocation::Standard,
            ),
            Self::L => (
                PhysicalKey::KeyL,
                LogicalKey::Character('l'),
                KeyLocation::Standard,
            ),
            Self::M => (
                PhysicalKey::KeyM,
                LogicalKey::Character('m'),
                KeyLocation::Standard,
            ),
            Self::N => (
                PhysicalKey::KeyN,
                LogicalKey::Character('n'),
                KeyLocation::Standard,
            ),
            Self::O => (
                PhysicalKey::KeyO,
                LogicalKey::Character('o'),
                KeyLocation::Standard,
            ),
            Self::P => (
                PhysicalKey::KeyP,
                LogicalKey::Character('p'),
                KeyLocation::Standard,
            ),
            Self::Q => (
                PhysicalKey::KeyQ,
                LogicalKey::Character('q'),
                KeyLocation::Standard,
            ),
            Self::R => (
                PhysicalKey::KeyR,
                LogicalKey::Character('r'),
                KeyLocation::Standard,
            ),
            Self::S => (
                PhysicalKey::KeyS,
                LogicalKey::Character('s'),
                KeyLocation::Standard,
            ),
            Self::T => (
                PhysicalKey::KeyT,
                LogicalKey::Character('t'),
                KeyLocation::Standard,
            ),
            Self::U => (
                PhysicalKey::KeyU,
                LogicalKey::Character('u'),
                KeyLocation::Standard,
            ),
            Self::V => (
                PhysicalKey::KeyV,
                LogicalKey::Character('v'),
                KeyLocation::Standard,
            ),
            Self::W => (
                PhysicalKey::KeyW,
                LogicalKey::Character('w'),
                KeyLocation::Standard,
            ),
            Self::X => (
                PhysicalKey::KeyX,
                LogicalKey::Character('x'),
                KeyLocation::Standard,
            ),
            Self::Y => (
                PhysicalKey::KeyY,
                LogicalKey::Character('y'),
                KeyLocation::Standard,
            ),
            Self::Z => (
                PhysicalKey::KeyZ,
                LogicalKey::Character('z'),
                KeyLocation::Standard,
            ),
            Self::Numpad0 => (
                PhysicalKey::Numpad0,
                LogicalKey::Character('0'),
                KeyLocation::Numpad,
            ),
            Self::Numpad1 => (
                PhysicalKey::Numpad1,
                LogicalKey::Character('1'),
                KeyLocation::Numpad,
            ),
            Self::Numpad2 => (
                PhysicalKey::Numpad2,
                LogicalKey::Character('2'),
                KeyLocation::Numpad,
            ),
            Self::Numpad3 => (
                PhysicalKey::Numpad3,
                LogicalKey::Character('3'),
                KeyLocation::Numpad,
            ),
            Self::Numpad4 => (
                PhysicalKey::Numpad4,
                LogicalKey::Character('4'),
                KeyLocation::Numpad,
            ),
            Self::Numpad5 => (
                PhysicalKey::Numpad5,
                LogicalKey::Character('5'),
                KeyLocation::Numpad,
            ),
            Self::Numpad6 => (
                PhysicalKey::Numpad6,
                LogicalKey::Character('6'),
                KeyLocation::Numpad,
            ),
            Self::Numpad7 => (
                PhysicalKey::Numpad7,
                LogicalKey::Character('7'),
                KeyLocation::Numpad,
            ),
            Self::Numpad8 => (
                PhysicalKey::Numpad8,
                LogicalKey::Character('8'),
                KeyLocation::Numpad,
            ),
            Self::Numpad9 => (
                PhysicalKey::Numpad9,
                LogicalKey::Character('9'),
                KeyLocation::Numpad,
            ),
            Self::Multiply => (
                PhysicalKey::NumpadMultiply,
                LogicalKey::Character('*'),
                KeyLocation::Numpad,
            ),
            Self::Plus => (
                PhysicalKey::NumpadAdd,
                LogicalKey::Character('+'),
                KeyLocation::Numpad,
            ),
            Self::NumpadEnter => (
                PhysicalKey::NumpadEnter,
                LogicalKey::Named(RuffleNamedKey::Enter),
                KeyLocation::Numpad,
            ),
            Self::NumpadMinus => (
                PhysicalKey::NumpadSubtract,
                LogicalKey::Character('-'),
                KeyLocation::Numpad,
            ),
            Self::NumpadPeriod => (
                PhysicalKey::NumpadDecimal,
                LogicalKey::Character('.'),
                KeyLocation::Numpad,
            ),
            Self::NumpadSlash => (
                PhysicalKey::NumpadDivide,
                LogicalKey::Character('/'),
                KeyLocation::Numpad,
            ),
            Self::F1 => (
                PhysicalKey::F1,
                LogicalKey::Named(RuffleNamedKey::F1),
                KeyLocation::Standard,
            ),
            Self::F2 => (
                PhysicalKey::F2,
                LogicalKey::Named(RuffleNamedKey::F2),
                KeyLocation::Standard,
            ),
            Self::F3 => (
                PhysicalKey::F3,
                LogicalKey::Named(RuffleNamedKey::F3),
                KeyLocation::Standard,
            ),
            Self::F4 => (
                PhysicalKey::F4,
                LogicalKey::Named(RuffleNamedKey::F4),
                KeyLocation::Standard,
            ),
            Self::F5 => (
                PhysicalKey::F5,
                LogicalKey::Named(RuffleNamedKey::F5),
                KeyLocation::Standard,
            ),
            Self::F6 => (
                PhysicalKey::F6,
                LogicalKey::Named(RuffleNamedKey::F6),
                KeyLocation::Standard,
            ),
            Self::F7 => (
                PhysicalKey::F7,
                LogicalKey::Named(RuffleNamedKey::F7),
                KeyLocation::Standard,
            ),
            Self::F8 => (
                PhysicalKey::F8,
                LogicalKey::Named(RuffleNamedKey::F8),
                KeyLocation::Standard,
            ),
            Self::F9 => (
                PhysicalKey::F9,
                LogicalKey::Named(RuffleNamedKey::F9),
                KeyLocation::Standard,
            ),
            Self::F10 => (
                PhysicalKey::F10,
                LogicalKey::Named(RuffleNamedKey::F10),
                KeyLocation::Standard,
            ),
            Self::F11 => (
                PhysicalKey::F11,
                LogicalKey::Named(RuffleNamedKey::F11),
                KeyLocation::Standard,
            ),
            Self::F12 => (
                PhysicalKey::F12,
                LogicalKey::Named(RuffleNamedKey::F12),
                KeyLocation::Standard,
            ),
            Self::Semicolon => (
                PhysicalKey::Semicolon,
                LogicalKey::Character(';'),
                KeyLocation::Standard,
            ),
            Self::Equals => (
                PhysicalKey::Equal,
                LogicalKey::Character('='),
                KeyLocation::Standard,
            ),
            Self::Comma => (
                PhysicalKey::Comma,
                LogicalKey::Character(','),
                KeyLocation::Standard,
            ),
            Self::Minus => (
                PhysicalKey::Minus,
                LogicalKey::Character('-'),
                KeyLocation::Standard,
            ),
            Self::Period => (
                PhysicalKey::Period,
                LogicalKey::Character('.'),
                KeyLocation::Standard,
            ),
            Self::Slash => (
                PhysicalKey::Slash,
                LogicalKey::Character('/'),
                KeyLocation::Standard,
            ),
            Self::Grave => (
                PhysicalKey::Backquote,
                LogicalKey::Character('`'),
                KeyLocation::Standard,
            ),
            Self::LBracket => (
                PhysicalKey::BracketLeft,
                LogicalKey::Character('['),
                KeyLocation::Standard,
            ),
            Self::Backslash => (
                PhysicalKey::Backslash,
                LogicalKey::Character('\\'),
                KeyLocation::Standard,
            ),
            Self::RBracket => (
                PhysicalKey::BracketRight,
                LogicalKey::Character(']'),
                KeyLocation::Standard,
            ),
            Self::Apostrophe => (
                PhysicalKey::Quote,
                LogicalKey::Character('\''),
                KeyLocation::Standard,
            ),
            Self::Unknown
            | Self::MouseLeft
            | Self::MouseRight
            | Self::MouseMiddle
            | Self::Numpad
            | Self::F13
            | Self::F14
            | Self::F15
            | Self::F16
            | Self::F17
            | Self::F18
            | Self::F19
            | Self::F20
            | Self::F21
            | Self::F22
            | Self::F23
            | Self::F24
            | Self::NumLock
            | Self::ScrollLock => return None,
        };
        Some(KeyDescriptor {
            physical_key,
            logical_key,
            key_location,
        })
    }

    pub fn from_egui_key(key: egui::Key) -> Option<Self> {
        use egui::Key;
        Some(match key {
            Key::ArrowDown => Self::Down,
            Key::ArrowLeft => Self::Left,
            Key::ArrowRight => Self::Right,
            Key::ArrowUp => Self::Up,
            Key::Escape => Self::Escape,
            Key::Tab => Self::Tab,
            Key::Backspace => Self::Backspace,
            Key::Enter => Self::Return,
            Key::Space => Self::Space,
            Key::Insert => Self::Insert,
            Key::Delete => Self::Delete,
            Key::Home => Self::Home,
            Key::End => Self::End,
            Key::PageUp => Self::PgUp,
            Key::PageDown => Self::PgDown,
            Key::Num0 => Self::Key0,
            Key::Num1 => Self::Key1,
            Key::Num2 => Self::Key2,
            Key::Num3 => Self::Key3,
            Key::Num4 => Self::Key4,
            Key::Num5 => Self::Key5,
            Key::Num6 => Self::Key6,
            Key::Num7 => Self::Key7,
            Key::Num8 => Self::Key8,
            Key::Num9 => Self::Key9,
            Key::A => Self::A,
            Key::B => Self::B,
            Key::C => Self::C,
            Key::D => Self::D,
            Key::E => Self::E,
            Key::F => Self::F,
            Key::G => Self::G,
            Key::H => Self::H,
            Key::I => Self::I,
            Key::J => Self::J,
            Key::K => Self::K,
            Key::L => Self::L,
            Key::M => Self::M,
            Key::N => Self::N,
            Key::O => Self::O,
            Key::P => Self::P,
            Key::Q => Self::Q,
            Key::R => Self::R,
            Key::S => Self::S,
            Key::T => Self::T,
            Key::U => Self::U,
            Key::V => Self::V,
            Key::W => Self::W,
            Key::X => Self::X,
            Key::Y => Self::Y,
            Key::Z => Self::Z,
            Key::F1 => Self::F1,
            Key::F2 => Self::F2,
            Key::F3 => Self::F3,
            Key::F4 => Self::F4,
            Key::F5 => Self::F5,
            Key::F6 => Self::F6,
            Key::F7 => Self::F7,
            Key::F8 => Self::F8,
            Key::F9 => Self::F9,
            Key::F10 => Self::F10,
            Key::F11 => Self::F11,
            Key::F12 => Self::F12,
            Key::Comma => Self::Comma,
            Key::Period => Self::Period,
            Key::Semicolon => Self::Semicolon,
            Key::Equals => Self::Equals,
            Key::Minus => Self::Minus,
            Key::Slash => Self::Slash,
            Key::Backslash => Self::Backslash,
            Key::OpenBracket => Self::LBracket,
            Key::CloseBracket => Self::RBracket,
            Key::Quote => Self::Apostrophe,
            Key::Backtick => Self::Grave,
            _ => return None,
        })
    }
}

pub fn to_aliases<T: ValueEnum>(variants: &[T]) -> String {
    variants
        .iter()
        .map(|variant| {
            variant
                .to_possible_value()
                .expect("Must have a PossibleValue")
                .get_name_and_aliases()
                .next()
                .expect("Must have one alias")
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Maps one physical source key to one or more target keys (supporting combos like `l=a+s`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMapping {
    pub source: NamedKeyCode,
    pub targets: Vec<NamedKeyCode>,
}

impl KeyMapping {
    pub fn new(source: NamedKeyCode, targets: Vec<NamedKeyCode>) -> Result<Self, Error> {
        if source.to_key_descriptor().is_none() {
            return Err(anyhow!("unsupported source key `{}`", source.as_str()));
        }
        let mut deduped = Vec::new();
        for target in targets {
            if target.to_key_descriptor().is_none() {
                return Err(anyhow!("unsupported target key `{}`", target.as_str()));
            }
            if !deduped.contains(&target) {
                deduped.push(target);
            }
        }
        if deduped.is_empty() {
            return Err(anyhow!(
                "key mapping for `{}` must specify at least one target key",
                source.as_str()
            ));
        }
        Ok(Self {
            source,
            targets: deduped,
        })
    }

    pub fn format_targets(&self) -> String {
        self.targets
            .iter()
            .map(|k| k.display_label())
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

impl fmt::Display for KeyMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let targets = self
            .targets
            .iter()
            .map(|k| k.as_str())
            .collect::<Vec<_>>()
            .join("+");
        write!(f, "{}={targets}", self.source.as_str())
    }
}

/// Parses `<source>=<target1>[+<target2>...]` case-insensitively.
pub fn parse_key_mapping(mapping: &str) -> Result<KeyMapping, Error> {
    let pos = mapping.find('=').ok_or_else(|| {
        anyhow!("invalid <source key>=<target key[+target key...]>: no `=` found in `{mapping}`")
    })?;
    let source_str = mapping[..pos].trim();
    let targets_str = mapping[pos + 1..].trim();
    let source = NamedKeyCode::from_str(source_str, true).map_err(|err| {
        anyhow!(
            "Could not parse <source key>: {err}\n  The possible values are: {}",
            to_aliases(NamedKeyCode::value_variants())
        )
    })?;

    let mut targets = Vec::new();
    for part in targets_str.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let target = NamedKeyCode::from_str(part, true).map_err(|err| {
            anyhow!(
                "Could not parse <target key>: {err}\n  The possible values are: {}",
                to_aliases(NamedKeyCode::value_variants())
            )
        })?;
        targets.push(target);
    }
    KeyMapping::new(source, targets)
}

/// Merges base mappings with overrides (later entries win per source key).
pub fn merge_key_mappings(base: &[KeyMapping], overrides: &[KeyMapping]) -> Vec<KeyMapping> {
    let mut merged: Vec<KeyMapping> = base.to_vec();
    for entry in overrides {
        if let Some(existing) = merged.iter_mut().find(|m| m.source == entry.source) {
            existing.targets.clone_from(&entry.targets);
        } else {
            merged.push(entry.clone());
        }
    }
    merged
}

pub fn preset_wasd_arrows() -> Vec<KeyMapping> {
    vec![
        KeyMapping {
            source: NamedKeyCode::W,
            targets: vec![NamedKeyCode::Up],
        },
        KeyMapping {
            source: NamedKeyCode::S,
            targets: vec![NamedKeyCode::Down],
        },
        KeyMapping {
            source: NamedKeyCode::A,
            targets: vec![NamedKeyCode::Left],
        },
        KeyMapping {
            source: NamedKeyCode::D,
            targets: vec![NamedKeyCode::Right],
        },
    ]
}

pub fn preset_wasd_uio_jkl() -> Vec<KeyMapping> {
    let mut mappings = preset_wasd_arrows();
    mappings.extend([
        KeyMapping {
            source: NamedKeyCode::J,
            targets: vec![NamedKeyCode::A],
        },
        KeyMapping {
            source: NamedKeyCode::U,
            targets: vec![NamedKeyCode::A],
        },
        KeyMapping {
            source: NamedKeyCode::K,
            targets: vec![NamedKeyCode::S],
        },
        KeyMapping {
            source: NamedKeyCode::I,
            targets: vec![NamedKeyCode::S],
        },
        KeyMapping {
            source: NamedKeyCode::L,
            targets: vec![NamedKeyCode::A, NamedKeyCode::S],
        },
        KeyMapping {
            source: NamedKeyCode::O,
            targets: vec![NamedKeyCode::A, NamedKeyCode::S],
        },
    ]);
    mappings
}

/// Stateful, single-pass keyboard remapper with refcounted target keys to prevent
/// stuck keys across many-to-one, one-to-many combos, cyclic swaps, and focus loss.
#[derive(Debug, Default)]
pub struct KeyboardRemapper {
    mappings: HashMap<PhysicalKey, Vec<KeyDescriptor>>,
    /// Tracks which physical source keys are currently holding each target physical key.
    active_sources: HashMap<PhysicalKey, HashSet<PhysicalKey>>,
    /// Snapshot of targets dispatched when a source key went down (survives live remap updates).
    pressed_targets: HashMap<PhysicalKey, Vec<KeyDescriptor>>,
}

impl KeyboardRemapper {
    pub fn from_mappings(entries: &[KeyMapping]) -> Self {
        let mut remapper = Self::default();
        remapper.set_mappings(entries);
        remapper
    }

    /// Replaces the mapping table and releases any currently held remapped keys.
    pub fn set_mappings(&mut self, entries: &[KeyMapping]) -> Vec<PlayerEvent> {
        let released = self.release_all();
        self.mappings.clear();
        for entry in entries {
            let Some(src_desc) = entry.source.to_key_descriptor() else {
                continue;
            };
            let targets: Vec<KeyDescriptor> = entry
                .targets
                .iter()
                .filter_map(|t| t.to_key_descriptor())
                .collect();
            if !targets.is_empty() {
                self.mappings.insert(src_desc.physical_key, targets);
            }
        }
        released
    }

    /// Remaps a key descriptor event using single-pass lookup (never recursive).
    pub fn remap_descriptor(
        &mut self,
        state: ElementState,
        original: KeyDescriptor,
        bypass: bool,
    ) -> Vec<PlayerEvent> {
        let source = original.physical_key;
        match state {
            ElementState::Pressed => {
                if bypass {
                    return vec![PlayerEvent::KeyDown { key: original }];
                }
                let targets = self
                    .mappings
                    .get(&source)
                    .cloned()
                    .unwrap_or_else(|| vec![original]);
                if self.mappings.contains_key(&source) {
                    self.pressed_targets.insert(source, targets.clone());
                }
                let mut events = Vec::with_capacity(targets.len());
                for target in targets {
                    let holders = self.active_sources.entry(target.physical_key).or_default();
                    if holders.insert(source) && holders.len() == 1 {
                        events.push(PlayerEvent::KeyDown { key: target });
                    }
                }
                events
            }
            ElementState::Released => {
                let targets = if let Some(held) = self.pressed_targets.remove(&source) {
                    held
                } else {
                    vec![original]
                };
                let mut events = Vec::with_capacity(targets.len());
                for target in targets {
                    let should_release =
                        if let Some(holders) = self.active_sources.get_mut(&target.physical_key) {
                            holders.remove(&source);
                            if holders.is_empty() {
                                self.active_sources.remove(&target.physical_key);
                                true
                            } else {
                                false
                            }
                        } else {
                            // Unpaired release (e.g. bypassed press): forward verbatim.
                            true
                        };
                    if should_release {
                        events.push(PlayerEvent::KeyUp { key: target });
                    }
                }
                events
            }
        }
    }

    pub fn remap_key_event(&mut self, event: &KeyEvent, bypass: bool) -> Vec<PlayerEvent> {
        let original = crate::util::winit_input_to_ruffle_key_descriptor(event);
        self.remap_descriptor(event.state, original, bypass)
    }

    /// Releases every currently active target key (call on focus loss or live reload).
    pub fn release_all(&mut self) -> Vec<PlayerEvent> {
        let mut to_release = Vec::new();
        for (_, targets) in self.pressed_targets.drain() {
            for target in targets {
                if self.active_sources.remove(&target.physical_key).is_some() {
                    to_release.push(PlayerEvent::KeyUp { key: target });
                }
            }
        }
        self.active_sources.clear();
        to_release
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_phys(ev: &PlayerEvent) -> (bool, PhysicalKey) {
        match ev {
            PlayerEvent::KeyDown { key } => (true, key.physical_key),
            PlayerEvent::KeyUp { key } => (false, key.physical_key),
            other => panic!("expected key event, got {other:?}"),
        }
    }

    #[test]
    fn parses_single_and_combo_mappings() {
        let single = parse_key_mapping("W=up").expect("valid single mapping");
        assert_eq!(single.source, NamedKeyCode::W);
        assert_eq!(single.targets, vec![NamedKeyCode::Up]);

        let combo = parse_key_mapping("l = a + s + a").expect("valid combo mapping");
        assert_eq!(combo.source, NamedKeyCode::L);
        assert_eq!(combo.targets, vec![NamedKeyCode::A, NamedKeyCode::S]);
        assert_eq!(combo.to_string(), "l=a+s");

        assert!(parse_key_mapping("no_equals").is_err());
        assert!(parse_key_mapping("w=").is_err());
        assert!(parse_key_mapping("badkey=up").is_err());
        assert!(parse_key_mapping("mouse-left=up").is_err());
    }

    #[test]
    fn refcounts_many_to_one_targets() {
        let mut remapper = KeyboardRemapper::from_mappings(&[
            parse_key_mapping("j=a").unwrap(),
            parse_key_mapping("u=a").unwrap(),
        ]);
        let j = NamedKeyCode::J.to_key_descriptor().unwrap();
        let u = NamedKeyCode::U.to_key_descriptor().unwrap();

        let down_j = remapper.remap_descriptor(ElementState::Pressed, j, false);
        assert_eq!(
            down_j.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(true, PhysicalKey::KeyA)]
        );
        // Pressing U while J is held should NOT emit a second KeyDown(A).
        assert!(remapper
            .remap_descriptor(ElementState::Pressed, u, false)
            .is_empty());
        // Releasing J while U is still held should NOT release A.
        assert!(remapper
            .remap_descriptor(ElementState::Released, j, false)
            .is_empty());
        // Releasing U finally releases A.
        let up_u = remapper.remap_descriptor(ElementState::Released, u, false);
        assert_eq!(
            up_u.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::KeyA)]
        );
    }

    #[test]
    fn handles_one_to_many_combos_and_non_recursive_swaps() {
        let mut remapper = KeyboardRemapper::from_mappings(&preset_wasd_uio_jkl());
        let a = NamedKeyCode::A.to_key_descriptor().unwrap();
        let l = NamedKeyCode::L.to_key_descriptor().unwrap();

        // A -> ArrowLeft must not recurse into punch1.
        let down_a = remapper.remap_descriptor(ElementState::Pressed, a, false);
        assert_eq!(
            down_a.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(true, PhysicalKey::ArrowLeft)]
        );
        let up_a = remapper.remap_descriptor(ElementState::Released, a, false);
        assert_eq!(
            up_a.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::ArrowLeft)]
        );

        // L -> A + S fires both simultaneously and releases both cleanly.
        let down_l = remapper.remap_descriptor(ElementState::Pressed, l, false);
        assert_eq!(
            down_l.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(true, PhysicalKey::KeyA), (true, PhysicalKey::KeyS)]
        );
        let up_l = remapper.remap_descriptor(ElementState::Released, l, false);
        assert_eq!(
            up_l.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::KeyA), (false, PhysicalKey::KeyS)]
        );
    }

    #[test]
    fn release_all_and_live_reload_prevent_stuck_keys() {
        let mut remapper = KeyboardRemapper::from_mappings(&preset_wasd_arrows());
        let w = NamedKeyCode::W.to_key_descriptor().unwrap();

        let down_w = remapper.remap_descriptor(ElementState::Pressed, w, false);
        assert_eq!(
            down_w.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(true, PhysicalKey::ArrowUp)]
        );

        // Switching mappings while W is held releases ArrowUp cleanly.
        let released = remapper.set_mappings(&[]);
        assert_eq!(
            released.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::ArrowUp)]
        );

        // Releasing physical W after reload forwards unmapped KeyUp(W).
        let up_w = remapper.remap_descriptor(ElementState::Released, w, false);
        assert_eq!(
            up_w.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::KeyW)]
        );
    }

    #[test]
    fn bypass_skips_remapping_for_shortcuts_and_text_input() {
        let mut remapper = KeyboardRemapper::from_mappings(&preset_wasd_arrows());
        let a = NamedKeyCode::A.to_key_descriptor().unwrap();
        let down = remapper.remap_descriptor(ElementState::Pressed, a, true);
        assert_eq!(
            down.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(true, PhysicalKey::KeyA)]
        );
        let up = remapper.remap_descriptor(ElementState::Released, a, true);
        assert_eq!(
            up.iter().map(key_phys).collect::<Vec<_>>(),
            vec![(false, PhysicalKey::KeyA)]
        );
    }

    #[test]
    fn merge_overrides_matching_source_only() {
        let merged = merge_key_mappings(
            &preset_wasd_arrows(),
            &[parse_key_mapping("w=space").unwrap()],
        );
        assert_eq!(merged.len(), 4);
        assert_eq!(
            merged
                .iter()
                .find(|m| m.source == NamedKeyCode::W)
                .unwrap()
                .targets,
            vec![NamedKeyCode::Space]
        );
    }
}
