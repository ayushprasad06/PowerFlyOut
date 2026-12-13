import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { actions, type Action } from "../settings/preferences";
import { getMenuSettings, type MenuSnapshot, type MenuPrefs } from "../services/settings";
import "./flyout.css";

function Buttons({ prefs }: { prefs: MenuPrefs }) {
  const items = prefs.order.filter((id) => prefs.visible.includes(id));
  const [selected, select] = useState<Action>(prefs.highlighted);
  const group = useRef<HTMLDivElement>(null);
  const vertical = prefs.position === "Left" || prefs.position === "Right";
  useEffect(() => {
    const focus = () => group.current?.querySelector<HTMLButtonElement>("[tabindex='0']")?.focus();
    if (document.hasFocus()) focus();
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  }, []);
  function navigate(event: KeyboardEvent) {
    const step = ["ArrowDown", "ArrowRight"].includes(event.key)
      ? 1
      : ["ArrowUp", "ArrowLeft"].includes(event.key)
        ? -1
        : 0;
    if (!step) return;
    event.preventDefault();
    const next = (items.indexOf(selected) + step + items.length) % items.length;
    group.current?.querySelectorAll("button")[next]?.focus();
  }
  return (
    <div
      ref={group}
      className="native-menu"
      role="toolbar"
      aria-label="Power menu"
      aria-orientation={vertical ? "vertical" : "horizontal"}
      data-theme={prefs.theme}
      data-motion={prefs.animations}
      style={
        {
          "--fill": 100 - prefs.transparency + "%",
          "--menu-scale": prefs.size / 100,
        } as CSSProperties
      }
      onKeyDown={navigate}
    >
      {items.map((id) => {
        const { icon: Icon, label } = actions[id];
        return (
          <button
            key={id}
            type="button"
            aria-label={label}
            aria-pressed={selected === id}
            tabIndex={selected === id ? 0 : -1}
            onFocus={() => select(id)}
            onClick={() => select(id)}
          >
            <Icon size={Math.round((38 * prefs.size) / 100)} />
            {prefs.labels && <span>{label}</span>}
          </button>
        );
      })}
    </div>
  );
}

export default function Flyout() {
  const [snapshot, setSnapshot] = useState<MenuSnapshot>();
  useEffect(() => {
    let active = true;
    function apply(next: MenuSnapshot) {
      if (active)
        setSnapshot((previous) =>
          !previous || next.revision >= previous.revision ? next : previous,
        );
    }
    // Subscribe before reading: a cold window can miss the initial open event.
    const win = getCurrentWindow();
    const subscription = win.listen<MenuSnapshot>("menu-changed", (event) => apply(event.payload));
    subscription
      .then(() => {
        if (active) return getMenuSettings().then(apply);
      })
      .catch(console.error);
    function dismiss(event: globalThis.KeyboardEvent) {
      if (event.key === "Escape") win.close().catch(console.error);
    }
    window.addEventListener("keydown", dismiss);
    return () => {
      active = false;
      subscription.then((unlisten) => unlisten()).catch(console.error);
      window.removeEventListener("keydown", dismiss);
    };
  }, []);
  return snapshot ? <Buttons key={snapshot.revision} prefs={snapshot.prefs} /> : null;
}
