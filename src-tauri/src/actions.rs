use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PowerAction {
    Lock,
}

impl PowerAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::Lock => "lock",
        }
    }

    pub fn execute(self) -> Result<(), String> {
        match self {
            Self::Lock => lock_session(),
        }
    }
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
