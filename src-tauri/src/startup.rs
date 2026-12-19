// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use std::io::{self, ErrorKind};
use windows::{
    ApplicationModel::{StartupTask, StartupTaskState},
    Win32::{
        Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER},
        Storage::Packaging::Appx::GetCurrentPackageFullName,
    },
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_SET_VALUE},
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVAL: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "PowerFlyOut";
const WINDOWS_DISABLED: &str = "Enable PowerFlyOut in Windows Settings > Apps > Startup.";

#[derive(serde::Serialize)]
pub struct StartupStatus {
    enabled: bool,
    message: Option<&'static str>,
}

pub(crate) fn packaged() -> io::Result<bool> {
    // With an empty buffer Windows reports the required length for a packaged process.
    match unsafe { GetCurrentPackageFullName(&mut 0, None) } {
        ERROR_INSUFFICIENT_BUFFER => Ok(true),
        APPMODEL_ERROR_NO_PACKAGE => Ok(false),
        error => Err(io::Error::from_raw_os_error(error.0 as i32)),
    }
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn run_command() -> io::Result<String> {
    let exe = std::env::current_exe()?;
    Ok(format!(r#""{}" --startup"#, exe.display()))
}

fn standalone(root: &RegKey, change: Option<bool>) -> io::Result<StartupStatus> {
    let command = run_command()?;
    if change == Some(true) {
        if command.encode_utf16().count() > 260 {
            return Err(io::Error::other(
                "Move PowerFlyOut to a shorter path to enable startup.",
            ));
        }
        root.create_subkey(RUN)?.0.set_value(NAME, &command)?;
    } else if change == Some(false) {
        optional(
            root.open_subkey_with_flags(RUN, KEY_SET_VALUE)
                .and_then(|key| key.delete_value(NAME)),
        )?;
    }
    let registered = optional(
        root.open_subkey(RUN)
            .and_then(|key| key.get_value::<String, _>(NAME)),
    )? == Some(command);
    // Explorer owns this override. Only Windows Settings should change it.
    let blocked = registered
        && optional(
            root.open_subkey(APPROVAL)
                .and_then(|key| key.get_raw_value(NAME)),
        )?
        .is_some_and(|value| matches!(value.bytes.first(), Some(3 | 7)));
    Ok(StartupStatus {
        enabled: registered && !blocked,
        message: blocked.then_some(WINDOWS_DISABLED),
    })
}

pub fn enable_first_run_default() -> io::Result<()> {
    // Windows applies the MSIX default from the manifest.
    if !packaged()? {
        standalone(&RegKey::predef(HKEY_CURRENT_USER), Some(true))?;
    }
    Ok(())
}

async fn startup(change: Option<bool>) -> Result<StartupStatus, Box<dyn std::error::Error>> {
    if !packaged()? {
        return Ok(standalone(&RegKey::predef(HKEY_CURRENT_USER), change)?);
    }
    let task = StartupTask::GetAsync(&"PowerFlyOutStartup".into())?.await?;
    match (change, task.State()?) {
        (Some(true), StartupTaskState::Disabled) => {
            task.RequestEnableAsync()?.await?;
        }
        (Some(false), StartupTaskState::Enabled) => task.Disable()?,
        _ => {}
    }
    let state = task.State()?;
    Ok(StartupStatus {
        enabled: matches!(
            state,
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
        ),
        message: match state {
            StartupTaskState::DisabledByUser => Some(WINDOWS_DISABLED),
            StartupTaskState::EnabledByPolicy | StartupTaskState::DisabledByPolicy => {
                Some("Your organization manages launch at startup.")
            }
            _ => None,
        },
    })
}

#[tauri::command]
pub async fn get_startup() -> Result<StartupStatus, String> {
    startup(None).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_startup(enabled: bool) -> Result<StartupStatus, String> {
    startup(Some(enabled)).await.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_registration_round_trip() -> io::Result<()> {
        // Use an isolated registry subtree so the test never registers a sign-in app.
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!(r"Software\PowerFlyOut.StartupTest.{}", std::process::id());
        let (root, _) = user.create_subkey(&path)?;
        let result = (|| -> io::Result<()> {
            assert!(!standalone(&root, None)?.enabled);
            assert!(standalone(&root, Some(true))?.enabled);
            assert!(standalone(&root, None)?.enabled);
            let value: String = root.open_subkey(RUN)?.get_value(NAME)?;
            assert_eq!(
                value,
                format!(r#""{}" --startup"#, std::env::current_exe()?.display())
            );
            let blocked = winreg::RegValue {
                bytes: [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0].as_slice().into(),
                vtype: winreg::enums::REG_BINARY,
            };
            root.create_subkey(APPROVAL)?
                .0
                .set_raw_value(NAME, &blocked)?;
            assert!(!standalone(&root, None)?.enabled);
            assert_eq!(standalone(&root, None)?.message, Some(WINDOWS_DISABLED));
            assert!(!standalone(&root, Some(false))?.enabled);
            assert!(!standalone(&root, Some(false))?.enabled);
            assert!(root.open_subkey(RUN)?.get_raw_value(NAME).is_err());
            Ok(())
        })();
        drop(root);
        user.delete_subkey_all(path)?;
        result
    }
}
