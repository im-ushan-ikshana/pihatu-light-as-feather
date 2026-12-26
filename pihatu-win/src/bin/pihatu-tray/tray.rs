use std::cell::Cell;

use std::fmt::Display;

use pihatu_core::Repaya;
use pihatu_settings::account::TRAY_CLASS;
use pihatu_settings::keyboard::{self, repaya, set_repaya};
use pihatu_settings::{STARTUP, has_studio, open_guide, open_studio};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

const TITLE: PCWSTR = w!("Pihatu (පිහාටු)");
/// Sent to our window when something happens to the icon.
const ICON_EVENT: u32 = WM_APP;
const ICON_ID: u32 = 1;
/// The icon was chosen with the keyboard. In the Windows headers this is a macro.
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
/// The icon's number in pihatu.rc.
const ICON_RESOURCE: PCWSTR = PCWSTR(std::ptr::without_provenance(1));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Command {
    // Zero is what a menu returns when nothing was chosen.
    Studio = 1,
    Guide,
    ModernRepaya,
    Startup,
    Keyboard,
    Exit,
}

impl Command {
    const ALL: [Self; 6] = [
        Self::Studio,
        Self::Guide,
        Self::ModernRepaya,
        Self::Startup,
        Self::Keyboard,
        Self::Exit,
    ];

    fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|&c| c as i32 == id)
    }

    fn label(self) -> PCWSTR {
        match self {
            Self::Studio => w!("Open Studio"),
            Self::Guide => w!("Typing guide"),
            Self::ModernRepaya => w!("Modern repaya (කර්ම)"),
            Self::Startup => w!("Start with Windows"),
            Self::Keyboard => w!("Switch on or repair the keyboard"),
            Self::Exit => w!("Exit"),
        }
    }

    /// Whether to tick it, for those that can be on or off.
    fn is_on(self) -> pihatu_settings::Result<bool> {
        match self {
            Self::ModernRepaya => Ok(repaya()? == Repaya::Modern),
            Self::Startup => STARTUP.is_on(),
            Self::Studio | Self::Guide | Self::Keyboard | Self::Exit => Ok(false),
        }
    }

    /// The keyboard list is something for Studio, if there is one.
    fn is_offered(self, studio: bool) -> bool {
        match self {
            Self::Studio => studio,
            Self::Keyboard => !studio,
            _ => true,
        }
    }

    /// Greyed out if its state cannot be read: flipping it blindly would be a gamble.
    fn menu_flags(self) -> MENU_ITEM_FLAGS {
        match self.is_on() {
            Ok(true) => MF_CHECKED,
            Ok(false) => MF_UNCHECKED,
            Err(_) => MF_GRAYED,
        }
    }
}

thread_local! {
    /// What Explorer broadcasts when it has restarted and lost all icons.
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Shows the feather until the user chooses Exit. `problems` are what went wrong while setting
/// up, to be told right away.
pub fn run(problems: &[pihatu_settings::Error]) -> Result<()> {
    // SAFETY: plain Win32 calls. The strings are constants, `class` and `message` outlive
    // the calls they are passed to, and `window_procedure` has the signature it needs.
    unsafe {
        // One feather is enough. Windows releases the mutex when the process ends.
        let _only = CreateMutexW(None, false, w!("Local\\PihatuTray"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            report_all(None, problems);
            return Ok(());
        }
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_procedure),
            hInstance: GetModuleHandleW(None)?.into(),
            lpszClassName: TRAY_CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        // Never shown, but a real window all the same: message-only windows do not get
        // broadcasts such as `TaskbarCreated`.
        let window = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            TRAY_CLASS,
            TITLE,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(class.hInstance),
            None,
        )?;
        // At sign-in the taskbar may not be there yet. If so, `TaskbarCreated` will follow.
        let _ = add_icon(window);
        report_all(Some(window), problems);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        // With NOTIFYICON_VERSION_4 the event is in the low word of `lparam`.
        ICON_EVENT => {
            if matches!(
                lparam.0 as u32 & 0xFFFF,
                WM_CONTEXTMENU | NIN_SELECT | NIN_KEYSELECT
            ) {
                on_icon_clicked(window);
            }
        }
        WM_DESTROY => {
            // SAFETY: `window` is ours, and `PostQuitMessage` has no preconditions.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
                PostQuitMessage(0);
            }
        }
        _ if message == TASKBAR_CREATED.get() => {
            let _ = add_icon(window);
        }
        // SAFETY: passes on exactly what we were given.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}

fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON_ID,
        ..Default::default()
    }
}

fn add_icon(window: HWND) -> Result<()> {
    let mut tip = [0; 128];
    // SAFETY: `TITLE` is a NUL-terminated constant.
    for (slot, unit) in tip.iter_mut().zip(unsafe { TITLE.as_wide() }) {
        *slot = *unit;
    }
    let mut data = icon_data(window);
    data.szTip = tip;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
    data.uCallbackMessage = ICON_EVENT;
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    // SAFETY: `data` outlives the calls. The shell copies the icon, so it can be destroyed
    // right after.
    unsafe {
        data.hIcon = load_icon()?;
        let added = Shell_NotifyIconW(NIM_ADD, &data)
            .ok()
            .and_then(|()| Shell_NotifyIconW(NIM_SETVERSION, &data).ok());
        let _ = DestroyIcon(data.hIcon);
        added
    }
}

/// The icon in the size the notification area uses at the current display scaling.
fn load_icon() -> Result<HICON> {
    // SAFETY: `ICON_RESOURCE` is a resource number, which may stand in for a name.
    unsafe {
        let icon = LoadImageW(
            Some(GetModuleHandleW(None)?.into()),
            ICON_RESOURCE,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )?;
        Ok(HICON(icon.0))
    }
}

fn on_icon_clicked(window: HWND) {
    // SAFETY: `window` is ours. It is disabled while a message box of ours is open.
    if !unsafe { IsWindowEnabled(window) }.as_bool() {
        return;
    }
    match choose(window) {
        Ok(Some(command)) => carry_out(command, window),
        Ok(None) => {}
        Err(error) => report(Some(window), &error.message()),
    }
}

fn build_menu(studio: bool) -> Result<HMENU> {
    // SAFETY: the menu is live and the labels are constants.
    unsafe {
        let menu = CreatePopupMenu()?;
        for command in Command::ALL.into_iter().filter(|c| c.is_offered(studio)) {
            if matches!(command, Command::ModernRepaya | Command::Exit) {
                AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
            }
            AppendMenuW(
                menu,
                MF_STRING | command.menu_flags(),
                command as usize,
                command.label(),
            )?;
        }
        // Bold, as is customary for the main thing one can do here.
        let main = if studio {
            Command::Studio
        } else {
            Command::Guide
        };
        SetMenuDefaultItem(menu, main as u32, 0)?;
        Ok(menu)
    }
}

/// Shows the menu next to the pointer and waits for a choice.
fn choose(window: HWND) -> Result<Option<Command>> {
    let menu = build_menu(has_studio())?;
    let mut pointer = POINT::default();
    // SAFETY: `window` and `menu` are live, and `pointer` is a local.
    unsafe {
        GetCursorPos(&mut pointer)?;
        // Otherwise the menu would stay open when the user clicks elsewhere.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenuEx(
            menu,
            (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0,
            pointer.x,
            pointer.y,
            window,
            None,
        );
        let _ = DestroyMenu(menu);
        Ok(Command::from_id(chosen.0))
    }
}

fn carry_out(command: Command, window: HWND) {
    let result = match command {
        Command::Studio => open_studio(),
        Command::Guide => open_guide(),
        Command::ModernRepaya => repaya().and_then(|repaya| {
            set_repaya(match repaya {
                Repaya::Traditional => Repaya::Modern,
                Repaya::Modern => Repaya::Traditional,
            })
        }),
        Command::Startup => STARTUP.is_on().and_then(|on| STARTUP.set(!on)),
        Command::Keyboard => keyboard::add().map(|()| {
            // There is nothing to see here otherwise, unlike in Studio.
            say(
                Some(window),
                "Pihatu is under Win+Space now. Apps that are open may have to be restarted first.",
                MB_ICONINFORMATION,
            );
        }),
        Command::Exit => {
            // SAFETY: `window` is ours, and this is the thread that created it.
            if let Err(error) = unsafe { DestroyWindow(window) } {
                report(Some(window), &error.message());
            }
            return;
        }
    };
    if let Err(error) = result {
        report(Some(window), &error);
    }
}

fn report_all(window: Option<HWND>, problems: &[pihatu_settings::Error]) {
    if !problems.is_empty() {
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        report(window, &problems.join("\n\n"));
    }
}

fn report(window: Option<HWND>, error: &impl Display) {
    say(window, &error.to_string(), MB_ICONWARNING);
}

fn say(window: Option<HWND>, text: &str, icon: MESSAGEBOX_STYLE) {
    // SAFETY: `window` is ours and the strings outlive the call.
    unsafe {
        MessageBoxW(window, &HSTRING::from(text), TITLE, icon | MB_SETFOREGROUND);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_offers_every_command() {
        for studio in [true, false] {
            let menu = build_menu(studio).unwrap();
            for command in Command::ALL {
                assert_eq!(Command::from_id(command as i32), Some(command));
                // SAFETY: the menu is live.
                let state = unsafe { GetMenuState(menu, command as u32, MF_BYCOMMAND) };
                let there = state != u32::MAX;
                assert_eq!(there, command.is_offered(studio), "{command:?}");
                assert!(!there || (state & MF_CHECKED.0 != 0) == command.is_on().unwrap());
            }
            // SAFETY: the menu is live, and not used again.
            unsafe { DestroyMenu(menu) }.unwrap();
        }
        assert!(!has_studio(), "it is not next to this test");
        assert_eq!(Command::from_id(0), None);
    }

    #[test]
    fn the_icon_is_embedded() {
        let icon = load_icon().unwrap();
        // SAFETY: the icon is ours, and not used again.
        unsafe { DestroyIcon(icon) }.unwrap();
    }
}
