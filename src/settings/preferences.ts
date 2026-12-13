import { BatteryCharging, LockKeyhole, LogOut, Moon, Power, RotateCw } from "lucide-react";

export const actions = {
  shutdown: { label: "Shut down", icon: Power },
  restart: { label: "Restart", icon: RotateCw },
  sleep: { label: "Sleep", icon: Moon },
  hibernate: { label: "Hibernate", icon: BatteryCharging },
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

export const defaults = {
  startup: true,
  confirm: false,
  theme: "System" as Theme,
  transparency: 15,
  labels: false,
  animations: true,
  position: "Center" as Position,
  order: defaultOrder,
  visible: defaultOrder.slice(0, 5),
  highlighted: "sleep" as Action,
  shortcutEnabled: true,
  shortcut: ["Ctrl", "Alt", "P"],
};
export type Preferences = typeof defaults;
export type PageProps = { prefs: Preferences; update: (changes: Partial<Preferences>) => void };
