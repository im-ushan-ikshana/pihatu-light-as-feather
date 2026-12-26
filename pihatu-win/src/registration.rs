use windows::Win32::Foundation::{
    E_UNEXPECTED, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, HMODULE,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::*;
use windows::core::{GUID, HSTRING, IUnknown, Interface, PCWSTR, Result, w};

use pihatu_settings::keyboard;

use crate::CLSID_PIHATU;

const PROFILE: GUID = GUID::from_u128(keyboard::PROFILE);
const NAME: &str = "Pihatu (පිහාටු)";
/// The layout to keep beneath Pihatu, for the keys it leaves alone. It takes more than this for
/// Windows to act on it: see `add` in `pihatu_settings::keyboard`.
const US_ENGLISH: usize = 0x0409_0409;

/// `GUID_TFCAT_TIPCAP_SECUREMODE` is left out on purpose. Without it Windows does not load
/// the service on the secure desktop at all.
const CATEGORIES: [GUID; 5] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
];

pub(crate) fn register() -> Result<()> {
    register_all().inspect_err(|_| {
        let _ = unregister(); // no half-installed input methods
    })
}

fn register_all() -> Result<()> {
    let path = dll_path()?;
    set_value(&class_key(), None, NAME)?;
    let server = format!("{}\\InprocServer32", class_key());
    set_value(&server, None, &path)?;
    set_value(&server, Some(w!("ThreadingModel")), "Apartment")?;

    let name: Vec<u16> = NAME.encode_utf16().collect();
    let icon_file: Vec<u16> = path.encode_utf16().collect();
    // SAFETY: the interfaces are live and all pointers are to constants.
    unsafe {
        profiles()?.RegisterProfile(
            &CLSID_PIHATU,
            keyboard::LANGUAGE,
            &PROFILE,
            &name,
            &icon_file,
            0, // the first icon in the file, which is the only one
            HKL(US_ENGLISH as *mut _),
            0,
            true,
            0,
        )?;
        let categories = categories()?;
        for category in &CATEGORIES {
            categories.RegisterCategory(&CLSID_PIHATU, category, &CLSID_PIHATU)?;
        }
    }
    Ok(())
}

/// Removes everything `register` adds, carrying on past whatever is already gone.
pub(crate) fn unregister() -> Result<()> {
    // SAFETY: the interfaces are live and all pointers are to constants.
    unsafe {
        if let Ok(categories) = categories() {
            for category in &CATEGORIES {
                let _ = categories.UnregisterCategory(&CLSID_PIHATU, category, &CLSID_PIHATU);
            }
        }
        if let Ok(profiles) = profiles() {
            let _ = profiles.UnregisterProfile(&CLSID_PIHATU, keyboard::LANGUAGE, &PROFILE, 0);
        }
    }
    // The calls above leave a skeleton of empty keys behind, all of it below our own id.
    let service = format!("Software\\Microsoft\\CTF\\TIP\\{{{CLSID_PIHATU:?}}}");
    delete_key(&service).and(delete_key(&class_key()))
}

/// Deletes a key with all that is in it. Fine if there is none.
fn delete_key(key: &str) -> Result<()> {
    // SAFETY: the string outlives the call.
    match unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &HSTRING::from(key)) } {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(()),
        result => result.ok(),
    }
}

fn profiles() -> Result<ITfInputProcessorProfileMgr> {
    // SAFETY: no preconditions beyond COM being initialised, which `regsvr32` sees to.
    unsafe {
        CoCreateInstance::<_, IUnknown>(
            &CLSID_TF_InputProcessorProfiles,
            None::<&IUnknown>,
            CLSCTX_INPROC_SERVER,
        )?
        .cast()
    }
}

fn categories() -> Result<ITfCategoryMgr> {
    // SAFETY: as above.
    unsafe {
        CoCreateInstance(
            &CLSID_TF_CategoryMgr,
            None::<&IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
    }
}

fn class_key() -> String {
    format!("Software\\Classes\\CLSID\\{{{CLSID_PIHATU:?}}}")
}

fn set_value(key: &str, name: Option<PCWSTR>, value: &str) -> Result<()> {
    let bytes: Vec<u8> = value
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut handle = HKEY::default();
    // SAFETY: the strings outlive the calls, `handle` is a local, and it is closed exactly
    // once, after its last use.
    unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(key),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut handle,
            None,
        )
        .ok()?;
        let result = RegSetValueExW(
            handle,
            name.unwrap_or(PCWSTR::null()),
            None,
            REG_SZ,
            Some(&bytes),
        );
        let _ = RegCloseKey(handle);
        result.ok()
    }
}

/// Where this DLL was loaded from.
fn dll_path() -> Result<String> {
    let mut module = HMODULE::default();
    let mut buffer = vec![0; 32_768]; // the longest path Windows allows
    // SAFETY: with FROM_ADDRESS the "name" is any address inside the module, and that of
    // one of its functions qualifies.
    let len = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(dll_path as fn() -> Result<String> as *const u16),
            &mut module,
        )?;
        GetModuleFileNameW(Some(module), &mut buffer) as usize
    };
    if len == 0 || len == buffer.len() {
        return Err(E_UNEXPECTED.into());
    }
    String::from_utf16(&buffer[..len]).map_err(|_| E_UNEXPECTED.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    use windows_registry::CURRENT_USER;

    /// Stands in for the registry of the whole computer.
    fn stand_in() -> String {
        std::env::var("PIHATU_TEST_REGISTRY").unwrap()
    }

    /// Runs `probe` in a process of its own, since it changes the registry under its feet.
    #[test]
    fn registering_and_removing() {
        let root = format!(r"Software\Pihatu-test-{}-machine", std::process::id());
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["registration::tests::probe", "--exact", "--ignored"])
            .env("PIHATU_TEST_REGISTRY", &root)
            .output()
            .unwrap();
        let _ = CURRENT_USER.remove_tree(&root);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }

    #[test]
    #[ignore = "run by `registering_and_removing`"]
    fn probe() {
        // SAFETY: no preconditions.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .unwrap();
        // COM looks up its own classes in the real registry, so that has to come first.
        let _loaded = (profiles().unwrap(), categories().unwrap());

        let root = CURRENT_USER.create(stand_in()).unwrap();
        // SAFETY: the key is open. From here on this process, and no other, takes it for
        // HKEY_LOCAL_MACHINE.
        unsafe { RegOverridePredefKey(HKEY_LOCAL_MACHINE, Some(HKEY(root.as_raw()))) }
            .ok()
            .unwrap();

        for _ in 0..2 {
            register().unwrap(); // the second time as a repair would
        }
        let server = root
            .open(format!("{}\\InprocServer32", class_key()))
            .unwrap();
        assert_eq!(server.get_string("").unwrap(), dll_path().unwrap());
        assert_eq!(server.get_string("ThreadingModel").unwrap(), "Apartment");

        let service = format!(r"SOFTWARE\Microsoft\CTF\TIP\{{{CLSID_PIHATU:?}}}");
        let profile = format!(
            r"{service}\LanguageProfile\0x{:08x}\{{{PROFILE:?}}}",
            keyboard::LANGUAGE
        );
        let profile = root.open(profile).unwrap();
        assert_eq!(profile.get_string("Description").unwrap(), NAME);
        assert_eq!(profile.get_string("IconFile").unwrap(), dll_path().unwrap());
        assert_eq!(profile.get_u32("IconIndex").unwrap(), 0);
        assert_eq!(
            profile.get_string("SubstituteLayout").unwrap(),
            "0x04090409"
        );
        for category in CATEGORIES {
            let key = format!(r"{service}\Category\Category\{{{category:?}}}\{{{CLSID_PIHATU:?}}}");
            assert!(root.open(key).is_ok(), "{category:?}");
        }
        let secure = format!(r"{service}\Category\Category\{{{GUID_TFCAT_TIPCAP_SECUREMODE:?}}}");
        assert!(root.open(secure).is_err(), "not on the secure desktop");

        unregister().unwrap();
        assert!(root.open(class_key()).is_err());
        assert!(root.open(&service).is_err());
        unregister().unwrap(); // nothing left to do, which is fine
    }

    #[test]
    fn registry_paths() {
        assert_eq!(
            class_key(),
            "Software\\Classes\\CLSID\\{5A015226-603E-4F9F-BCF3-0E1E015DF17C}"
        );
        assert!(std::path::Path::new(&dll_path().unwrap()).is_file());
    }
}
