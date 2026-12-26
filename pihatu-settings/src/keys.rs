//! What is printed on the user's keys.
//!
//! Keys that Pihatu leaves alone are typed by the ordinary layout Windows keeps beneath it. That
//! should be US English; see `keyboard::add`. But it is up to Windows, and to what else is on the
//! account, and with its own Sinhala layout in that place the key for a full stop types `ග`, and
//! those for `, ; ' " [ ]` and more are letters as well. So what would come out is checked against
//! what the user sees on the key.

use pihatu_core::Filter;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// The layout the user has for Latin letters, which is taken for what is printed on the keys.
/// US English if there is none.
#[derive(Clone, Copy)]
pub struct Printed {
    latin: Option<HKL>,
}

/// What a key types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Typed {
    /// According to what is printed on it.
    pub printed: char,
    /// If left to the layout that is active now.
    pub beneath: Option<char>,
}

impl Printed {
    /// Looks through the user's keyboards in their order.
    pub fn find() -> Self {
        let mut layouts = [HKL::default(); 32];
        // SAFETY: the slice says how long it is.
        let count = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
        let latin = layouts
            .into_iter()
            .take(count.max(0) as usize)
            .find(|&layout| {
                const LETTERS: [u32; 3] = [0x10, 0x1E, 0x24]; // Q, A and J on a US keyboard
                LETTERS.iter().all(|&scan| {
                    character(layout, key_at(layout, scan), scan, false)
                        .is_some_and(|c| c.is_ascii_lowercase())
                })
            });
        Self { latin }
    }

    /// Reads a key press as Windows reports it: the virtual key and the details that come with
    /// it (`lParam`). `None` for keys that do not type anything, and for the number pad, which
    /// is the same in all layouts.
    pub fn read(self, virtual_key: u16, details: isize, shift: bool) -> Option<Typed> {
        let key = VIRTUAL_KEY(virtual_key);
        if key == VK_PACKET || key == VK_PROCESSKEY {
            return None; // characters from a program, not from a key
        }
        // SAFETY: no preconditions.
        let beneath = unsafe { GetKeyboardLayout(0) };
        let mut scan = (details >> 16) as u32 & 0xFF;
        let extended = details >> 24 & 1 != 0;
        if scan == 0 {
            // Pressed by a program that did not say which key it is on.
            // SAFETY: no preconditions.
            scan = unsafe { MapVirtualKeyExW(key.0.into(), MAPVK_VK_TO_VSC, Some(beneath)) };
        }
        if extended || !types(scan) {
            return None;
        }
        Some(Typed {
            printed: self.character(scan, shift)?,
            beneath: character(beneath, key, scan, shift),
        })
    }

    /// Finds the key that has typed `c` in the layout that is active now, and returns what is
    /// printed on it. For programs that only get to see the character.
    pub fn instead_of(self, c: char) -> Option<char> {
        let c = u16::try_from(c).ok()?;
        // SAFETY: no preconditions.
        let (key, shift, scan) = unsafe {
            let beneath = GetKeyboardLayout(0);
            let found = VkKeyScanExW(c, beneath);
            let key = u32::from(found as u16 & 0xFF);
            let scan = MapVirtualKeyExW(key, MAPVK_VK_TO_VSC, Some(beneath));
            (found, found >> 8 & 7, scan)
        };
        // -1 if there is no such key; anything but Shift would be a shortcut.
        (key != -1 && shift <= 1 && types(scan))
            .then(|| self.character(scan, shift == 1))
            .flatten()
    }

    fn character(self, scan: u32, shift: bool) -> Option<char> {
        match self.latin {
            Some(layout) => character(layout, key_at(layout, scan), scan, shift),
            None => us_english(scan, shift),
        }
    }
}

/// Whether the key at this place types characters: the four rows and the space bar, but not
/// what is around them, such as Enter, Shift and the number pad.
fn types(scan: u32) -> bool {
    matches!(
        scan,
        0x02..=0x0D | 0x10..=0x1B | 0x1E..=0x29 | 0x2B..=0x35 | 0x39 | 0x56 | 0x73 | 0x7D
    )
}

fn key_at(layout: HKL, scan: u32) -> VIRTUAL_KEY {
    // SAFETY: no preconditions.
    VIRTUAL_KEY(unsafe { MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK_EX, Some(layout)) } as u16)
}

fn character(layout: HKL, key: VIRTUAL_KEY, scan: u32, shift: bool) -> Option<char> {
    /// Without it, asking about an accent would put that accent on the next letter typed.
    const LEAVE_NO_TRACE: u32 = 1 << 2;
    let mut held = [0; 256];
    held[usize::from(VK_SHIFT.0)] = if shift { 0x80 } else { 0 };
    let mut text = [0; 8];
    // SAFETY: the buffers are as large as they are said to be.
    let len = unsafe {
        ToUnicodeEx(
            key.0.into(),
            scan,
            &held,
            &mut text,
            LEAVE_NO_TRACE,
            Some(layout),
        )
    };
    // Custom layouts can have invisible characters on a key. Those are left to Windows.
    let c = char::from_u32(text[0].into())
        .filter(|&c| len != 0 && !c.is_control() && Filter::new().allows(c))?;
    // A negative length means an accent that waits for its letter. Pihatu has no use for those,
    // and what the user wants is the quotation mark.
    Some(match c {
        '´' if len < 0 => '\'',
        '¨' if len < 0 => '"',
        c => c,
    })
}

fn us_english(scan: u32, shift: bool) -> Option<char> {
    const ROWS: [(u32, &str, &str); 6] = [
        (0x02, "1234567890-=", "!@#$%^&*()_+"),
        (0x10, "qwertyuiop[]", "QWERTYUIOP{}"),
        (0x1E, "asdfghjkl;'`", "ASDFGHJKL:\"~"),
        (0x2B, "\\zxcvbnm,./", "|ZXCVBNM<>?"),
        (0x39, " ", " "),
        (0x56, "\\", "|"),
    ];
    ROWS.iter().find_map(|&(first, plain, shifted)| {
        let row = if shift { shifted } else { plain };
        let place = scan.checked_sub(first)? as usize;
        row.as_bytes().get(place).copied().map(char::from)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: usize = 0x0409_0409;
    const SINHALA: usize = 0x045B_045B;

    /// The layout, if it is one of the user's. Tests do not add any, since that would change the
    /// user's list.
    fn loaded(id: usize) -> Option<HKL> {
        let mut layouts = [HKL::default(); 32];
        // SAFETY: the slice says how long it is.
        let count = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) } as usize;
        layouts[..count]
            .iter()
            .copied()
            .find(|layout| layout.0 as usize & 0xFFFF_FFFF == id)
    }

    #[test]
    fn the_built_in_layout_is_that_of_windows() {
        let Some(us) = loaded(US) else {
            return eprintln!("skipped: there is no US English keyboard on this computer");
        };
        for scan in (0..0x80).filter(|&scan| types(scan) && ![0x73, 0x7D].contains(&scan)) {
            for shift in [false, true] {
                let expected = character(us, key_at(us, scan), scan, shift);
                assert_eq!(us_english(scan, shift), expected, "{scan:#x} {shift}");
            }
        }
    }

    /// Why all of this is needed, and that it works, on computers that have the layout.
    #[test]
    fn the_sinhala_layout_types_something_else() {
        let Some(sinhala) = loaded(SINHALA) else {
            return eprintln!("skipped: there is no Sinhala keyboard on this computer");
        };
        let us = Printed { latin: None };
        for (scan, shift, printed, beneath) in [
            (0x34, false, '.', 'ග'),
            (0x33, false, ',', 'ල'),
            (0x27, false, ';', 'ත'),
            (0x28, false, '\'', '.'),
            (0x28, true, '"', ','),
            (0x39, true, ' ', '\u{A0}'),
        ] {
            assert_eq!(us.character(scan, shift), Some(printed));
            let typed = character(sinhala, key_at(sinhala, scan), scan, shift);
            assert_eq!(typed, Some(beneath));
        }
        // Digits are the same, and can be left alone.
        assert_eq!(character(sinhala, VK_7, 0x08, false), Some('7'));
    }

    #[test]
    fn only_typing_keys_are_read() {
        let printed = Printed::find();
        let press = |key: VIRTUAL_KEY, scan: isize, extended: isize| {
            printed.read(key.0, scan << 16 | extended << 24, false)
        };
        assert!(press(VK_A, 0x1E, 0).is_some());
        assert_eq!(press(VK_SPACE, 0x39, 0).unwrap().printed, ' ');
        for (key, scan, extended) in [
            (VK_RETURN, 0x1C, 0),
            (VK_BACK, 0x0E, 0),
            (VK_TAB, 0x0F, 0),
            (VK_SHIFT, 0x2A, 0),
            (VK_F5, 0x3F, 0),
            (VK_LEFT, 0x4B, 1),
            (VK_NUMPAD4, 0x4B, 0),
            (VK_DIVIDE, 0x35, 1),
            (VK_PACKET, 0x34, 0),
        ] {
            assert_eq!(press(key, scan, extended), None, "{key:?}");
        }
        // Without a place, as pressed by a program.
        assert!(press(VK_A, 0, 0).is_some());
        assert_eq!(press(VK_RETURN, 0, 0), None);
    }

    #[test]
    fn a_character_leads_back_to_its_key() {
        let printed = Printed::find();
        for c in ['a', 'A', '7', ' '] {
            assert_eq!(printed.instead_of(c), Some(c));
        }
        assert_eq!(printed.instead_of('ණ'), None);
    }
}
