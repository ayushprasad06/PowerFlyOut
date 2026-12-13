import { invoke } from "@tauri-apps/api/core";

export function getExtraResponsiveness() {
  return invoke<boolean>("get_extra_responsiveness");
}

export function setExtraResponsiveness(enabled: boolean) {
  return invoke<void>("set_extra_responsiveness", { enabled });
}
