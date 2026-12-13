use windows::Win32::Foundation::{ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
    SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Power::{
    GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES, SetSuspendState,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{Error, Owned};

fn supports_sleep(caps: &SYSTEM_POWER_CAPABILITIES) -> bool {
    caps.SystemS1 || caps.SystemS2 || caps.SystemS3 || caps.AoAc
}

pub fn check_available() -> Result<(), String> {
    let mut caps = SYSTEM_POWER_CAPABILITIES::default();
    if !unsafe { GetPwrCapabilities(&mut caps) } {
        return Err(format!(
            "Could not check Windows sleep support: {}",
            Error::from_thread()
        ));
    }
    if !supports_sleep(&caps) {
        return Err("Sleep is unavailable on this PC.".into());
    }
    Ok(())
}

// Restore the token exactly as it was, including when the suspend request fails.
struct ShutdownPrivilege {
    token: Owned<HANDLE>,
    previous: TOKEN_PRIVILEGES,
}

impl ShutdownPrivilege {
    fn enable() -> windows::core::Result<Self> {
        let mut token = Owned::default();
        let mut luid = Default::default();
        unsafe {
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_QUERY | TOKEN_ADJUST_PRIVILEGES,
                &mut *token,
            )?;
            LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut luid)?;
        }
        let requested = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let mut previous = TOKEN_PRIVILEGES::default();
        let mut length = 0;
        unsafe {
            AdjustTokenPrivileges(
                *token,
                false,
                Some(&requested),
                size_of::<TOKEN_PRIVILEGES>() as u32,
                Some(&mut previous),
                Some(&mut length),
            )?;
            // Windows can report success even when the account lacks the requested right.
            if GetLastError() == ERROR_NOT_ALL_ASSIGNED {
                return Err(Error::from_hresult(ERROR_NOT_ALL_ASSIGNED.to_hresult()));
            }
        }
        Ok(Self { token, previous })
    }
}

impl Drop for ShutdownPrivilege {
    fn drop(&mut self) {
        if self.previous.PrivilegeCount != 0 {
            if let Err(error) = unsafe {
                AdjustTokenPrivileges(*self.token, false, Some(&self.previous), 0, None, None)
            } {
                eprintln!("Could not restore the Windows shutdown privilege: {error}");
            }
        }
    }
}

pub(super) fn suspend() -> Result<(), String> {
    let _privilege = ShutdownPrivilege::enable()
        .map_err(|error| format!("Could not enable permission to put this PC to sleep: {error}"))?;
    // Request standby and leave Windows wake events enabled.
    if unsafe { SetSuspendState(false, false, false) } {
        Ok(())
    } else {
        Err(format!(
            "Windows could not put this PC to sleep: {}",
            Error::from_thread()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_classic_or_modern_standby_and_excludes_hibernation() {
        let caps = SYSTEM_POWER_CAPABILITIES::default();
        assert!(!supports_sleep(&caps));
        assert!(!supports_sleep(&SYSTEM_POWER_CAPABILITIES {
            SystemS4: true,
            ..caps
        }));
        for supported in [
            SYSTEM_POWER_CAPABILITIES {
                SystemS1: true,
                ..caps
            },
            SYSTEM_POWER_CAPABILITIES {
                SystemS2: true,
                ..caps
            },
            SYSTEM_POWER_CAPABILITIES {
                SystemS3: true,
                ..caps
            },
            SYSTEM_POWER_CAPABILITIES { AoAc: true, ..caps },
        ] {
            assert!(supports_sleep(&supported));
        }
    }
}
