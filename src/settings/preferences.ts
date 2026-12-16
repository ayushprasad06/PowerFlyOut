// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { createContext } from "react";
import { Snowflake, LockKeyhole, LogOut, Moon, Power, RotateCw } from "lucide-react";

export const actions = {
  shutdown: { label: "Shut down", icon: Power },
  restart: { label: "Restart", icon: RotateCw },
  sleep: { label: "Sleep", icon: Moon },
  hibernate: { label: "Hibernate", icon: Snowflake },
  lock: { label: "Lock", icon: LockKeyhole },
  signout: { label: "Sign out", icon: LogOut },
};
export type Action = keyof typeof actions;
export const defaultOrder: Action[] = [
  "shutdown",
  "restart",
  "sleep",
  "hibernate",
  "lock",
  "signout",
];
export const positions = ["Top", "Center", "Bottom", "Left", "Right"] as const;
export type Position = (typeof positions)[number];
export type Theme = "Light" | "Dark" | "System";
export const menuSizes = [
  { label: "Extra small", percent: 70 },
  { label: "Small", percent: 85 },
  { label: "Medium", percent: 100 },
  { label: "Large", percent: 120 },
  { label: "Extra large", percent: 140 },
] as const;

export const defaults = {
  confirm: false,
  confirmRestart: false,
  theme: "System" as Theme,
  acrylicEnabled: true,
  transparency: 50,
  standardTransparency: 57,
  size: 100,
  labels: true,
  accentIndicator: true,
  animations: true,
  position: "Center" as Position,
  order: defaultOrder,
  visible: defaultOrder.slice(0, 5),
  highlighted: "sleep" as Action,
  shortcutEnabled: true,
  shortcut: ["Alt", "Q"],
};
export type Preferences = typeof defaults;
export type PageProps = { prefs: Preferences; update: (changes: Partial<Preferences>) => void };

export type AcrylicStatus = "available" | "energySaver" | "transparencyOff" | "both" | "highContrast" | "unavailable";
export const AcrylicContext = createContext<AcrylicStatus>("unavailable");

export function menuLayout({ order, visible, position }: Pick<Preferences, "order" | "visible" | "position">) {
  return {
    items: order.filter((id) => visible.includes(id)),
    vertical: position === "Left" || position === "Right",
  };
}

// The standard slider spans 0–35% actual transparency. Preserve exact preset
// targets even though their positions on the 0–100 slider are rounded.
const standardPresets: Record<number, number> = { 17: 6, 57: 20, 86: 30 };
export function menuSurface(
  prefs: Pick<Preferences, "acrylicEnabled" | "transparency" | "standardTransparency">,
  status: AcrylicStatus,
) {
  const acrylic = prefs.acrylicEnabled && status === "available";
  const level = acrylic ? prefs.transparency : prefs.standardTransparency;
  const transparency = acrylic ? level * 0.9 : (standardPresets[level] ?? level * 0.35);
  const opacity = status === "highContrast" ? 100 : 100 - transparency;
  return { acrylic, level, opacity: opacity + "%" };
}
