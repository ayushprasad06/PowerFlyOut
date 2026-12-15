// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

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
  transparency: 85,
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
