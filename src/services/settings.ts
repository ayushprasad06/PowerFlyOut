// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { invoke } from "@tauri-apps/api/core";
import type { AcrylicStatus, Preferences } from "../settings/preferences";

export function getExtraResponsiveness() {
  return invoke<boolean>("get_extra_responsiveness");
}

export function setExtraResponsiveness(enabled: boolean) {
  return invoke<void>("set_extra_responsiveness", { enabled });
}

export function menuFields(prefs: Preferences) {
  return {
    confirm: prefs.confirm,
    confirmRestart: prefs.confirmRestart,
    order: prefs.order,
    visible: prefs.visible,
    highlighted: prefs.highlighted,
    theme: prefs.theme,
    position: prefs.position,
    transparency: prefs.transparency,
    standardTransparency: prefs.standardTransparency,
    acrylicEnabled: prefs.acrylicEnabled,
    size: prefs.size,
    labels: prefs.labels,
    accentIndicator: prefs.accentIndicator,
    animations: prefs.animations,
  };
}

type MenuPrefs = ReturnType<typeof menuFields>;
export type MenuSnapshot = {
  nativeCorners: boolean;
  acrylicStatus: AcrylicStatus;
  revision: number;
  exitMs: number;
  needsFirstFrame: boolean;
  preview: boolean;
  confirming: "shutdown" | "restart" | null;
  prefs: MenuPrefs;
};

export function getMenuSettings() {
  return invoke<MenuSnapshot>("get_menu_settings");
}

export function setMenuSettings(prefs: MenuPrefs) {
  return invoke<MenuSnapshot>("set_menu_settings", { prefs });
}

export type StartupStatus = { enabled: boolean; message: string | null };

export function getStartup() {
  return invoke<StartupStatus>("get_startup");
}

export function setStartup(enabled: boolean) {
  return invoke<StartupStatus>("set_startup", { enabled });
}
