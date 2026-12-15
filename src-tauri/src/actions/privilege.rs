// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use windows::Win32::Foundation::{ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
    SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{Error, Owned};

// Restore the original token privileges even if the Windows call fails.
pub(super) struct ShutdownPrivilege {
    token: Owned<HANDLE>,
    previous: TOKEN_PRIVILEGES,
}

impl ShutdownPrivilege {
    pub(super) fn enable() -> windows::core::Result<Self> {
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
        if self.previous.PrivilegeCount == 0 {
            return;
        }
        if let Err(error) = unsafe {
            AdjustTokenPrivileges(*self.token, false, Some(&self.previous), 0, None, None)
        } {
            eprintln!("Could not restore the Windows shutdown privilege: {error}");
        }
    }
}
