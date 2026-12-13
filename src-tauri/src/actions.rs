use serde::Deserialize;

#[cfg(windows)]
mod suspend;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PowerAction {
    Lock,
    SignOut,
    Sleep,
    Hibernate,
}

impl PowerAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::Lock => "lock",
            Self::SignOut => "signout",
            Self::Sleep => "sleep",
            Self::Hibernate => "hibernate",
        }
    }

    pub fn execute(self) -> Result<(), String> {
        match self {
            Self::Lock => lock_session(),
            Self::SignOut => sign_out(),
            #[cfg(windows)]
            Self::Sleep | Self::Hibernate => suspend::request(self),
            #[cfg(not(windows))]
            Self::Sleep | Self::Hibernate => Err(format!("{} requires Windows.", self.id())),
        }
    }
}

#[cfg(windows)]
pub use suspend::check_available as check_suspend_available;

#[cfg(not(windows))]
pub fn check_suspend_available(action: PowerAction) -> Result<(), String> {
    Err(format!("{} requires Windows.", action.id()))
}

#[cfg(windows)]
fn lock_session() -> Result<(), String> {
    // User32 initiates a lock of the current interactive session. No elevation is required.
    unsafe { ::windows::Win32::System::Shutdown::LockWorkStation() }
        .map_err(|e| format!("Windows could not lock the session: {e}"))
}

#[cfg(not(windows))]
fn lock_session() -> Result<(), String> {
    Err("Session locking requires Windows.".into())
}

#[cfg(windows)]
fn sign_out() -> Result<(), String> {
    use ::windows::Win32::System::Shutdown::{
        ExitWindowsEx, EWX_LOGOFF, SHTDN_REASON_FLAG_PLANNED,
    };

    // Use normal session shutdown so applications can respond to unsaved work.
    unsafe { ExitWindowsEx(EWX_LOGOFF, SHTDN_REASON_FLAG_PLANNED) }
        .map_err(|e| format!("Windows could not sign you out: {e}"))
}

#[cfg(not(windows))]
fn sign_out() -> Result<(), String> {
    Err("Signing out requires Windows.".into())
}

#[derive(Clone, Copy, PartialEq)]
pub enum Opening {
    Preview,
    Live,
    Consumed,
}

impl Opening {
    // Called with the flyout mutex held, so only one request can consume a live opening.
    pub fn activate(&mut self, execute: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        if *self != Self::Live {
            return Err("This opening cannot execute a power action.".into());
        }
        execute()?;
        *self = Self::Consumed;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hibernate_button_selects_hibernate() {
        let action: PowerAction = serde_json::from_str(r#""hibernate""#).unwrap();
        assert!(matches!(action, PowerAction::Hibernate));
        assert_eq!(action.id(), "hibernate");
    }

    #[test]
    fn signout_button_id_dispatches_once() {
        let action: PowerAction = serde_json::from_str(r#""signout""#).unwrap();
        assert!(matches!(action, PowerAction::SignOut));
        let mut opening = Opening::Live;
        let mut calls = Vec::new();
        let mut record = || {
            calls.push(action.id());
            Ok(())
        };
        assert!(opening.activate(&mut record).is_ok());
        assert!(opening.activate(record).is_err());
        assert_eq!(calls, ["signout"]);
    }

    #[test]
    fn preview_and_duplicate_requests_never_reach_the_handler() {
        let mut opening = Opening::Preview;
        assert!(opening.activate(|| panic!("preview dispatched")).is_err());
        opening = Opening::Live;
        opening.activate(|| Ok(())).unwrap();
        assert!(opening.activate(|| panic!("duplicate dispatched")).is_err());
    }

    #[test]
    fn api_failure_allows_a_deliberate_retry() {
        let mut opening = Opening::Live;
        assert_eq!(
            opening.activate(|| Err("mock error".into())).unwrap_err(),
            "mock error"
        );
        assert!(opening.activate(|| Ok(())).is_ok());
    }
}
