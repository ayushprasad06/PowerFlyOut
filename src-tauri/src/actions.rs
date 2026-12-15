// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

#[cfg(windows)]
use ::windows::Win32::System::Shutdown::{EWX_POWEROFF, EWX_REBOOT, EXIT_WINDOWS_FLAGS};
use serde::Deserialize;

#[cfg(windows)]
mod privilege;
#[cfg(windows)]
mod suspend;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PowerAction {
    Shutdown,
    Restart,
    Lock,
    SignOut,
    Sleep,
    Hibernate,
}

impl PowerAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::Shutdown => "shutdown",
            Self::Restart => "restart",
            Self::Lock => "lock",
            Self::SignOut => "signout",
            Self::Sleep => "sleep",
            Self::Hibernate => "hibernate",
        }
    }

    pub fn execute(self) -> Result<(), String> {
        match self {
            #[cfg(windows)]
            Self::Shutdown => exit_system(EWX_POWEROFF, "shut down"),
            #[cfg(windows)]
            Self::Restart => exit_system(EWX_REBOOT, "restart"),
            #[cfg(not(windows))]
            Self::Shutdown | Self::Restart => Err(format!("{} requires Windows.", self.id())),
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
fn exit_system(flag: EXIT_WINDOWS_FLAGS, verb: &str) -> Result<(), String> {
    use ::windows::Win32::System::Shutdown::{ExitWindowsEx, SHTDN_REASON_FLAG_PLANNED};
    let _privilege = privilege::ShutdownPrivilege::enable()
        .map_err(|e| format!("Windows could not enable shutdown permission: {e}"))?;
    unsafe { ExitWindowsEx(flag, SHTDN_REASON_FLAG_PLANNED) }
        .map_err(|e| format!("Windows could not {verb} this PC: {e}"))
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
        EWX_LOGOFF, ExitWindowsEx, SHTDN_REASON_FLAG_PLANNED,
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
    Confirm(PowerAction),
    Consumed,
}

pub enum ConfirmationStep {
    Ask,
    Execute,
}

impl Opening {
    pub fn confirmation_step(
        self,
        action: PowerAction,
        confirmation_enabled: bool,
        confirmed: bool,
    ) -> Result<ConfirmationStep, String> {
        match (self, confirmation_enabled, confirmed) {
            (Self::Live, true, false) => Ok(ConfirmationStep::Ask),
            (Self::Live, false, false) => Ok(ConfirmationStep::Execute),
            (Self::Confirm(expected), true, true) if expected == action => {
                Ok(ConfirmationStep::Execute)
            }
            _ => Err("This power request is no longer active.".into()),
        }
    }
    pub fn require_live(self) -> Result<(), String> {
        if self != Self::Live {
            return Err("This opening cannot execute a power action.".into());
        }
        Ok(())
    }

    // The flyout mutex keeps the opening exclusive through the native call.
    pub fn activate(&mut self, execute: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.require_live()?;
        execute()?;
        *self = Self::Consumed;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmation_requires_a_live_request_and_a_matching_action() {
        for action in [PowerAction::Shutdown, PowerAction::Restart] {
            assert!(matches!(
                Opening::Live.confirmation_step(action, false, false),
                Ok(ConfirmationStep::Execute)
            ));
            assert!(matches!(
                Opening::Live.confirmation_step(action, true, false),
                Ok(ConfirmationStep::Ask)
            ));
            let prompt = Opening::Confirm(action);
            assert!(matches!(
                prompt.confirmation_step(action, true, true),
                Ok(ConfirmationStep::Execute)
            ));
            assert!(Opening::Live.confirmation_step(action, true, true).is_err());
            assert!(prompt.confirmation_step(action, true, false).is_err());
            for opening in [Opening::Preview, Opening::Consumed] {
                for enabled in [true, false] {
                    for confirmed in [true, false] {
                        assert!(
                            opening
                                .confirmation_step(action, enabled, confirmed)
                                .is_err()
                        );
                    }
                }
            }
        }
        assert!(
            Opening::Confirm(PowerAction::Shutdown)
                .confirmation_step(PowerAction::Restart, true, true)
                .is_err()
        );
    }

    #[test]
    fn hibernate_button_selects_hibernate() {
        let action: PowerAction = serde_json::from_str(r#""hibernate""#).unwrap();
        assert!(matches!(action, PowerAction::Hibernate));
        assert_eq!(action.id(), "hibernate");
    }

    #[test]
    fn signout_and_restart_button_ids_dispatch_once() {
        for id in ["signout", "restart"] {
            let action: PowerAction = serde_json::from_value(serde_json::json!(id)).unwrap();
            let mut opening = Opening::Live;
            let mut calls = Vec::new();
            let mut record = || {
                calls.push(action.id());
                Ok(())
            };
            assert!(opening.activate(&mut record).is_ok());
            assert!(opening.activate(record).is_err());
            assert_eq!(calls, [id]);
        }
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
