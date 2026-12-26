use std::path::Path;

use windows_registry::CURRENT_USER;

use crate::error::{Doing, Result, if_present};
use crate::programs::{TRAY, find};

const NAME: &str = "Pihatu";

/// Whether the tray icon appears when the user signs in. Studio never starts by itself, and
/// the keyboard does not need to be started.
pub struct Startup<'a> {
    /// Programs to start when the user signs in, by name.
    run: &'a str,
    /// Where Task Manager and Settings record that the user has turned one of them off.
    approved: &'a str,
}

pub const STARTUP: Startup = Startup {
    run: r"Software\Microsoft\Windows\CurrentVersion\Run",
    approved: r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
};

impl Startup<'_> {
    pub fn is_on(&self) -> Result<bool> {
        match find(TRAY) {
            Ok(tray) => self.starts(&tray),
            Err(_) => Ok(false), // what is not there does not start
        }
    }

    pub fn set(&self, on: bool) -> Result<()> {
        if on {
            self.turn_on(&find(TRAY)?)
        } else {
            self.turn_off()
        }
    }

    /// An entry left behind by a copy that has since moved does not count, and neither does
    /// one that has been turned off.
    fn starts(&self, program: &Path) -> Result<bool> {
        let entry = CURRENT_USER
            .open(self.run)
            .and_then(|key| key.get_string(NAME));
        let entry = if_present(entry).doing("read the list of startup apps")?;
        Ok(entry.is_some_and(|entry| entry == command(program)) && !self.is_turned_off()?)
    }

    fn turn_on(&self, program: &Path) -> Result<()> {
        const DOING: &str = "add itself to the startup apps";
        CURRENT_USER
            .create(self.run)
            .and_then(|key| key.set_string(NAME, command(program)))
            .doing(DOING)?;
        // The user has just asked for this here, so it overrides what they said there.
        self.forget_turned_off().doing(DOING)
    }

    fn turn_off(&self) -> Result<()> {
        const DOING: &str = "remove itself from the startup apps";
        self.remove_from(self.run).doing(DOING)?;
        self.forget_turned_off().doing(DOING)
    }

    fn is_turned_off(&self) -> Result<bool> {
        let state = CURRENT_USER
            .open(self.approved)
            .and_then(|key| key.get_value(NAME));
        let state = if_present(state).doing("read the list of startup apps")?;
        // An odd first byte means off. No record at all means nobody has touched it.
        Ok(state.is_some_and(|state| state.first().is_some_and(|flags| flags % 2 == 1)))
    }

    fn forget_turned_off(&self) -> windows::core::Result<()> {
        self.remove_from(self.approved)
    }

    fn remove_from(&self, key: &str) -> windows::core::Result<()> {
        let removed = CURRENT_USER
            .options()
            .write()
            .open(key)
            .and_then(|key| key.remove_value(NAME));
        if_present(removed).map(|_| ())
    }
}

/// Quoted, since the path is likely to contain `Program Files`.
fn command(program: &Path) -> String {
    format!("\"{}\"", program.display())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_registry::Type;

    #[test]
    fn switching_on_and_off() {
        // Stand-ins, so that the test leaves the real startup list alone.
        let root = format!(r"Software\Pihatu-test-{}-startup", std::process::id());
        let (run, approved) = (format!(r"{root}\Run"), format!(r"{root}\Approved"));
        let startup = Startup {
            run: &run,
            approved: &approved,
        };
        let tray = Path::new(r"C:\Program Files\Pihatu\pihatu-tray.exe");
        assert!(!startup.starts(tray).unwrap());
        startup.turn_off().unwrap(); // already off, which is fine

        startup.turn_on(tray).unwrap();
        assert!(startup.starts(tray).unwrap());
        assert!(
            !startup
                .starts(Path::new(r"C:\Moved\pihatu-tray.exe"))
                .unwrap()
        );

        let task_manager = CURRENT_USER.create(&approved).unwrap();
        task_manager
            .set_bytes(NAME, Type::Bytes, &[3, 0, 0, 0])
            .unwrap();
        assert!(!startup.starts(tray).unwrap(), "turned off in Task Manager");
        startup.turn_on(tray).unwrap();
        assert!(startup.starts(tray).unwrap());

        startup.turn_off().unwrap();
        assert!(!startup.starts(tray).unwrap());
        CURRENT_USER.remove_tree(&root).unwrap();
    }
}
