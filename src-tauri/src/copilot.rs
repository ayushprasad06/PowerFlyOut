// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use tauri::WebviewWindow;
use windows::{
    ApplicationModel::Package,
    Win32::{
        Foundation::PROPERTYKEY,
        System::{Com::StructuredStorage::PROPVARIANT, Variant::VT_LPWSTR},
        UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow},
    },
    core::{GUID, PWSTR},
};

// System.AppUserModel.ID overrides the process identity for this HWND only.
// https://learn.microsoft.com/windows/win32/shell/appids
const APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

// Startup and Settings share one process. If Settings inherits the provider's
// !App identity, Windows can toggle it instead of activating the flyout URI.
pub fn identify_settings(settings: &WebviewWindow) -> windows::core::Result<()> {
    let Ok(package) = Package::Current() else {
        return Ok(()); // Standalone builds have no MSIX entry points.
    };
    let family = package.Id()?.FamilyName()?;
    let mut id: Vec<u16> = format!("{family}!Settings\0").encode_utf16().collect();
    let hwnd = settings
        .hwnd()
        .map_err(|_| windows::core::Error::from_thread())?;
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd)?;
        // SetValue copies the string. The buffer belongs to id, so the borrowed
        // PROPVARIANT must never free it with PropVariantClear.
        let mut value = std::mem::ManuallyDrop::new(PROPVARIANT::default());
        let fields = &mut *value.Anonymous.Anonymous;
        fields.vt = VT_LPWSTR;
        fields.Anonymous.pwszVal = PWSTR(id.as_mut_ptr());
        store.SetValue(&APP_USER_MODEL_ID, &*value)?;
        store.Commit()
    }
}
