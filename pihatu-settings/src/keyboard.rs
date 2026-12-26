use pihatu_core::Repaya;
use windows::Win32::Foundation::{E_FAIL, HMODULE};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{BOOL, GUID, HSTRING, PCWSTR, s, w};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::error::{Doing, Error, Result, if_present};

/// How Windows knows the keyboard: the class in `pihatu.dll`, the entry in the list of
/// keyboards, and the language that entry is under (Sinhala, Sri Lanka).
pub const CLSID: u128 = 0x5a015226_603e_4f9f_bcf3_0e1e015df17c;
pub const PROFILE: u128 = 0x03dd6f6d_ebed_4c13_afb9_974f8ca635c7;
pub const LANGUAGE: u16 = 0x045B;

pub(crate) const KEY: &str = r"Software\Pihatu";
const MODERN_REPAYA: &str = "ModernRepaya";

/// The default, if the user has not chosen.
pub fn repaya() -> Result<Repaya> {
    repaya_in(KEY)
}

/// The keyboard follows the next time a text field gets the focus.
pub fn set_repaya(repaya: Repaya) -> Result<()> {
    set_repaya_in(KEY, repaya)
}

fn repaya_in(key: &str) -> Result<Repaya> {
    let modern = CURRENT_USER
        .open(key)
        .and_then(|key| key.get_u32(MODERN_REPAYA));
    let modern = if_present(modern).doing("read its settings")?;
    Ok(match modern {
        Some(1) => Repaya::Modern,
        _ => Repaya::Traditional,
    })
}

fn set_repaya_in(key: &str, repaya: Repaya) -> Result<()> {
    CURRENT_USER
        .create(key)
        .and_then(|key| key.set_u32(MODERN_REPAYA, (repaya == Repaya::Modern).into()))
        .doing("save the setting")
}

/// Whether the keyboard has been registered with Windows, for everyone on this computer.
pub fn is_installed() -> Result<bool> {
    let id = GUID::from_u128(CLSID);
    let class = LOCAL_MACHINE.open(format!(r"Software\Classes\CLSID\{{{id:?}}}"));
    let class = if_present(class).doing("check whether the keyboard is installed")?;
    Ok(class.is_some())
}

/// Whether the user finds the keyboard under Win+Space.
pub fn is_added() -> Result<bool> {
    is_chosen(&ours()).doing("read your list of keyboards")
}

/// Puts the keyboard under Win+Space, or tidies up there if it is already.
///
/// Beneath an input method Windows keeps an ordinary layout, for the keys the input method leaves
/// alone. For Pihatu that is US English, as asked for when registering, and it does not show. But
/// if other layouts for Sinhala are around when Pihatu is added, or have been, it can end up with
/// Windows' own Sinhala layout beneath, where the full stop is a letter, and US English next to
/// it as a second Sinhala keyboard. So make a clean start.
pub fn add() -> Result<()> {
    const DOING: &str = "add itself to your keyboards";
    let input = InputDll::load().doing(DOING)?;
    // In this order: Windows says yes to removing a layout that Pihatu sits on, and does not.
    input.uninstall(&ours()).doing(DOING)?;
    remove_layouts(&input).doing(DOING)?;
    input.install(&ours()).doing(DOING)?;
    if is_added()? {
        Ok(())
    } else {
        Err(Error::NotAdded)
    }
}

/// Leaves the list as if Pihatu had never been there, Sinhala included if that was its only
/// keyboard.
pub fn remove() -> Result<()> {
    const DOING: &str = "remove itself from your keyboards";
    let input = InputDll::load().doing(DOING)?;
    // The other way round than above, or an entry for Sinhala without any keyboard remains.
    remove_layouts(&input).doing(DOING)?;
    input.uninstall(&ours()).doing(DOING)
}

/// Removes the layouts Windows has put beneath or next to Pihatu, but not those the user has
/// chosen.
fn remove_layouts(input: &InputDll) -> windows::core::Result<()> {
    const US_ENGLISH: u32 = 0x0409;
    for layout in [US_ENGLISH, LANGUAGE.into()] {
        let layout = format!("{LANGUAGE:04X}:{layout:08X}");
        if !is_chosen(&layout)? {
            input.uninstall(&layout)?;
        }
    }
    Ok(())
}

/// Whether this is among the keyboards in the user's language settings. Not the same as what
/// Windows has loaded: that includes what it keeps beneath input methods.
fn is_chosen(keyboard: &str) -> windows::core::Result<bool> {
    let languages = CURRENT_USER.open(r"Control Panel\International\User Profile");
    let Some(languages) = if_present(languages)? else {
        return Ok(false);
    };
    for language in languages.keys()? {
        let language = languages.open(language)?;
        let mut keyboards = language.values()?;
        if keyboards.any(|(name, _)| name.eq_ignore_ascii_case(keyboard)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Pihatu's entry in such lists.
fn ours() -> String {
    let (class, profile) = (GUID::from_u128(CLSID), GUID::from_u128(PROFILE));
    format!("{LANGUAGE:04X}:{{{class:?}}}{{{profile:?}}}")
}

/// The part of Windows that keeps each user's list of keyboards. Documented, but without a
/// header or an import library.
struct InputDll(HMODULE);

impl InputDll {
    fn load() -> windows::core::Result<Self> {
        // SAFETY: a constant name, looked for in the system folder only. It stays loaded, so
        // the functions in it stay valid.
        unsafe { LoadLibraryExW(w!("input.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.map(Self)
    }

    fn install(&self, keyboard: &str) -> windows::core::Result<()> {
        self.install_layout_or_tip(keyboard, 0)
    }

    /// Fine if it is not installed.
    fn uninstall(&self, keyboard: &str) -> windows::core::Result<()> {
        const ILOT_UNINSTALL: u32 = 1;
        self.install_layout_or_tip(keyboard, ILOT_UNINSTALL)
    }

    fn install_layout_or_tip(&self, keyboard: &str, flags: u32) -> windows::core::Result<()> {
        type InstallLayoutOrTip = unsafe extern "system" fn(PCWSTR, u32) -> BOOL;
        let keyboard = HSTRING::from(format!("0x{keyboard}"));
        // SAFETY: the name belongs to a function of this type, and `keyboard` outlives the call.
        unsafe {
            let function = GetProcAddress(self.0, s!("InstallLayoutOrTip"))
                .ok_or_else(windows::core::Error::from_thread)?;
            let function: InstallLayoutOrTip = std::mem::transmute(function);
            if function(PCWSTR(keyboard.as_ptr()), flags).as_bool() {
                Ok(())
            } else {
                Err(E_FAIL.into()) // it does not say why
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repaya_survives_a_round_trip() {
        let key = format!(r"Software\Pihatu-test-{}-repaya", std::process::id());
        assert_eq!(repaya_in(&key).unwrap(), Repaya::Traditional);
        for repaya in [Repaya::Modern, Repaya::Traditional] {
            set_repaya_in(&key, repaya).unwrap();
            assert_eq!(repaya_in(&key).unwrap(), repaya);
        }

        // Someone else's idea of the value is reported, not guessed at.
        CURRENT_USER
            .create(&key)
            .and_then(|key| key.set_string(MODERN_REPAYA, "yes"))
            .unwrap();
        assert!(repaya_in(&key).is_err());
        CURRENT_USER.remove_tree(&key).unwrap();
    }

    #[test]
    fn keyboards_are_named_the_way_windows_does() {
        assert_eq!(
            ours(),
            "045B:{5A015226-603E-4F9F-BCF3-0E1E015DF17C}{03DD6F6D-EBED-4C13-AFB9-974F8CA635C7}"
        );
        assert!(!is_chosen("0000:00000000").unwrap());
        is_added().unwrap();
    }

    /// Changes the keyboards of whoever runs it, and only makes sense with Pihatu installed.
    /// Ends with Pihatu added.
    #[test]
    #[ignore = "changes your list of keyboards"]
    fn adding_and_removing() {
        assert!(is_installed().unwrap());
        for _ in 0..2 {
            add().unwrap();
            assert!(is_added().unwrap());
        }
        remove().unwrap();
        assert!(!is_added().unwrap());
        add().unwrap();
    }
}
