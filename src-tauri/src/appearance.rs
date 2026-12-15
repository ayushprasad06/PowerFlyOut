// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use serde::Serialize;
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use tauri::async_runtime::{Receiver, Sender, channel};
use windows::{
    Foundation::TypedEventHandler,
    UI::ViewManagement::{AccessibilitySettings, UISettings},
    Win32::{
        Foundation::HANDLE,
        System::{
            Power::{
                DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, GetSystemPowerStatus, HPOWERNOTIFY,
                POWERBROADCAST_SETTING, PowerRegisterSuspendResumeNotification,
                PowerSettingRegisterNotification, PowerSettingUnregisterNotification,
                PowerUnregisterSuspendResumeNotification, SYSTEM_POWER_STATUS,
            },
            SystemServices::GUID_POWER_SAVING_STATUS,
        },
        UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_POWERSETTINGCHANGE},
    },
    core::GUID,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AcrylicStatus {
    Available,
    EnergySaver,
    TransparencyOff,
    Both,
    HighContrast,
    Unavailable,
}

impl AcrylicStatus {
    fn detect(high_contrast: bool, saver: bool, effects: Option<bool>) -> Self {
        match (high_contrast, saver, effects) {
            (true, _, _) => Self::HighContrast,
            (_, true, Some(false)) => Self::Both,
            (_, true, _) => Self::EnergySaver,
            (_, false, Some(false)) => Self::TransparencyOff,
            (_, false, Some(true)) => Self::Available,
            (_, false, None) => Self::Unavailable,
        }
    }
}

// Windows 11 also supports Energy Saver while plugged in. The older battery
// saver flag alone can't represent that case. See WinNT.h GUID_ENERGY_SAVER_STATUS.
const ENERGY_SAVER: GUID = GUID::from_u128(0x550e8400_e29b_41d4_a716_446655440000);
static ENERGY_ACTIVE: AtomicBool = AtomicBool::new(false);
static CHANGES: OnceLock<Sender<()>> = OnceLock::new();

fn notify() {
    if let Some(sender) = CHANGES.get() {
        // Coalesce bursts. The async receiver reads the latest system state.
        let _ = sender.try_send(());
    }
}

unsafe extern "system" fn power_changed(
    _: *const std::ffi::c_void,
    event: u32,
    setting: *const std::ffi::c_void,
) -> u32 {
    if event == PBT_POWERSETTINGCHANGE && !setting.is_null() {
        // For this GUID Windows supplies a DWORD after the variable-length header.
        let change = unsafe { &*setting.cast::<POWERBROADCAST_SETTING>() };
        if change.PowerSetting == ENERGY_SAVER && change.DataLength == 4 {
            // Values 0, 1 and 2 fit in the low byte of the little-endian DWORD.
            ENERGY_ACTIVE.store(change.Data[0] != 0, Ordering::Relaxed);
        }
    }
    notify();
    0
}

pub struct SystemAppearance {
    ui: Option<UISettings>,
    accessibility: Option<AccessibilitySettings>,
    power: Vec<HPOWERNOTIFY>,
    resume: Option<HPOWERNOTIFY>,
}

impl SystemAppearance {
    pub fn watch() -> (Self, Receiver<()>) {
        let (sender, receiver) = channel(1);
        let _ = CHANGES.set(sender);
        let ui = UISettings::new().ok();
        let accessibility = AccessibilitySettings::new().ok();
        if let Some(settings) = &ui {
            let _ = settings.AdvancedEffectsEnabledChanged(&TypedEventHandler::new(|_, _| {
                notify();
                Ok(())
            }));
        }
        if let Some(settings) = &accessibility {
            let _ = settings.HighContrastChanged(&TypedEventHandler::new(|_, _| {
                notify();
                Ok(())
            }));
        }
        let mut subscription = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(power_changed),
            Context: std::ptr::null_mut(),
        };
        let recipient = HANDLE(std::ptr::from_mut(&mut subscription).cast());
        let mut power = Vec::new();
        // Registration delivers the initial value. Older systems may not
        // provide the newer notification, so also read GetSystemPowerStatus.
        for guid in [GUID_POWER_SAVING_STATUS, ENERGY_SAVER] {
            let mut handle = std::ptr::null_mut();
            if unsafe {
                PowerSettingRegisterNotification(
                    &guid,
                    DEVICE_NOTIFY_CALLBACK,
                    recipient,
                    &mut handle,
                )
            }
            .is_ok()
            {
                power.push(HPOWERNOTIFY(handle as isize));
            }
        }
        let mut handle = std::ptr::null_mut();
        let resume = unsafe {
            PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, recipient, &mut handle)
        }
        .is_ok()
        .then_some(HPOWERNOTIFY(handle as isize));
        (
            Self {
                ui,
                accessibility,
                power,
                resume,
            },
            receiver,
        )
    }

    pub fn status(&self) -> AcrylicStatus {
        let mut power = SYSTEM_POWER_STATUS::default();
        let battery_saver =
            unsafe { GetSystemPowerStatus(&mut power) }.is_ok() && power.SystemStatusFlag == 1;
        AcrylicStatus::detect(
            self.accessibility
                .as_ref()
                .and_then(|s| s.HighContrast().ok())
                .unwrap_or(false),
            battery_saver || ENERGY_ACTIVE.load(Ordering::Relaxed),
            self.ui
                .as_ref()
                .and_then(|s| s.AdvancedEffectsEnabled().ok()),
        )
    }
}

impl Drop for SystemAppearance {
    fn drop(&mut self) {
        unsafe {
            for handle in self.power.drain(..) {
                let _ = PowerSettingUnregisterNotification(handle);
            }
            if let Some(handle) = self.resume {
                let _ = PowerUnregisterSuspendResumeNotification(handle);
            }
        }
    }
}

#[test]
fn system_conditions_select_the_fallback_reason() {
    use AcrylicStatus::*;
    assert_eq!(AcrylicStatus::detect(false, false, Some(true)), Available);
    assert_eq!(AcrylicStatus::detect(false, true, Some(true)), EnergySaver);
    assert_eq!(
        AcrylicStatus::detect(false, false, Some(false)),
        TransparencyOff
    );
    assert_eq!(AcrylicStatus::detect(false, true, Some(false)), Both);
    assert_eq!(AcrylicStatus::detect(true, true, Some(false)), HighContrast);
    assert_eq!(AcrylicStatus::detect(false, false, None), Unavailable);
}
