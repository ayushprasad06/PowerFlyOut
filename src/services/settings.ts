import { invoke } from "@tauri-apps/api/core";

export function getExtraResponsiveness() {
  return invoke<boolean>("get_extra_responsiveness");
}

export function setExtraResponsiveness(enabled: boolean) {
  return invoke<void>("set_extra_responsiveness", { enabled });
}

export type MenuPrefs = Pick<
  import("../settings/preferences").Preferences,
  | "confirm"
  | "order"
  | "visible"
  | "highlighted"
  | "theme"
  | "position"
  | "transparency"
  | "size"
  | "labels"
  | "animations"
>;

export type MenuSnapshot = { revision: number; preview: boolean; confirming: boolean; prefs: MenuPrefs };

export function getMenuSettings() {
  return invoke<MenuSnapshot>("get_menu_settings");
}

export function setMenuSettings(prefs: MenuPrefs) {
  return invoke<MenuSnapshot>("set_menu_settings", { prefs });
}

export function menuFields({
  confirm,
  order,
  visible,
  highlighted,
  theme,
  position,
  transparency,
  size,
  labels,
  animations,
}: MenuPrefs): MenuPrefs {
  return { confirm, order, visible, highlighted, theme, position, transparency, size, labels, animations };
}
