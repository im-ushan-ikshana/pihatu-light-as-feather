use pihatu_core::{Key, Modifiers};
use pihatu_settings::keys::{Printed, Typed};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// A key press, as far as Pihatu is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pressed {
    pub key: Key,
    pub modifiers: Modifiers,
    /// What has to be typed on behalf of the key, because the layout beneath Pihatu would type
    /// something other than what is printed on it. See `pihatu_settings::keys`.
    pub instead: Option<char>,
}

/// Reads a key press together with the modifiers held right now.
///
/// Letters come from the key and Shift alone, so Caps Lock never gets a say and nothing needs
/// undoing.
pub(crate) fn read_key(key: WPARAM, details: LPARAM, printed: Printed) -> Pressed {
    let virtual_key = VIRTUAL_KEY(key.0 as u16);
    let shift = is_down(VK_SHIFT);
    let shortcut = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(is_down);
    let typed = printed.read(virtual_key.0, details.0, shift);
    #[cfg(test)]
    let typed = crate::tests::as_if_on_sinhala(typed);
    interpret(virtual_key, typed, shortcut)
}

fn interpret(virtual_key: VIRTUAL_KEY, typed: Option<Typed>, shortcut: bool) -> Pressed {
    let (key, instead) = match typed {
        Some(Typed { printed, beneath }) => (
            Key::Char(printed),
            // Letters are the engine's. Shortcuts are the application's, and go by the key.
            (!printed.is_ascii_alphabetic() && !shortcut && beneath != Some(printed))
                .then_some(printed),
        ),
        None => (without_character(virtual_key), None),
    };
    Pressed {
        key,
        modifiers: Modifiers {
            shortcut,
            caps_lock: false,
        },
        instead,
    }
}

fn without_character(key: VIRTUAL_KEY) -> Key {
    match key {
        VK_BACK => Key::Backspace,
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_MENU
        | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK => Key::Modifier,
        // Enter, the arrows, the number pad and the like all end a word.
        _ => Key::Other,
    }
}

fn is_down(key: VIRTUAL_KEY) -> bool {
    // SAFETY: no preconditions.
    unsafe { GetKeyState(key.0.into()) < 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(printed: char, beneath: char) -> Option<Typed> {
        Some(Typed {
            printed,
            beneath: Some(beneath),
        })
    }

    #[test]
    fn only_what_would_come_out_wrong_is_typed_instead() {
        let press = |typed, shortcut| {
            let pressed = interpret(VK_A, typed, shortcut);
            (pressed.key, pressed.instead)
        };
        assert_eq!(press(typed('t', 'එ'), false), (Key::Char('t'), None));
        assert_eq!(press(typed('.', 'ග'), false), (Key::Char('.'), Some('.')));
        assert_eq!(press(typed('7', '7'), false), (Key::Char('7'), None));
        assert_eq!(press(typed('.', 'ග'), true), (Key::Char('.'), None));
    }

    #[test]
    fn other_keys() {
        for (key, expected) in [
            (VK_BACK, Key::Backspace),
            (VK_LSHIFT, Key::Modifier),
            (VK_RETURN, Key::Other),
            (VK_LEFT, Key::Other),
            (VK_NUMPAD4, Key::Other),
            (VK_F5, Key::Other),
            (VK_PACKET, Key::Other),
        ] {
            assert_eq!(interpret(key, None, false).key, expected, "{key:?}");
        }
    }
}
