// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import { actions, menuSurface, type Action } from "../settings/preferences";
import { getMenuSettings, type MenuSnapshot } from "../services/settings";
import "./flyout.css";

function Buttons({ prefs, acrylicStatus, preview, revision, confirming, exitMs }: MenuSnapshot) {
  const question = confirming === "restart" ? "Restart this PC?" : "Shut down this PC?";
  const items = prefs.order.filter((id) => prefs.visible.includes(id));
  const [selected, select] = useState<Action>(prefs.highlighted);
  const group = useRef<HTMLDivElement>(null);
  const pending = useRef(false);
  const [error, setError] = useState("");
  const vertical = prefs.position === "Left" || prefs.position === "Right";
  useEffect(() => {
    const focus = () => group.current?.querySelector<HTMLButtonElement>("[data-autofocus], [tabindex='0']")?.focus();
    if (document.hasFocus()) focus();
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  }, [error]);
  async function activate(id: Action, confirmed = false) {
    select(id);
    if (preview || pending.current || exitMs) return;
    pending.current = true;
    try {
      await invoke("activate_action", { action: id, revision, confirmed });
    } catch (reason) {
      setError(String(reason));
    }
  }
  function cancelConfirmation() {
    if (pending.current) return;
    pending.current = true;
    getCurrentWindow().close().catch((reason) => {
      pending.current = false;
      setError(String(reason));
    });
  }
  function navigateConfirmation(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      cancelConfirmation();
      return;
    }
    if (!["Tab", "ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    const buttons = event.currentTarget.querySelectorAll("button");
    const next = document.activeElement === buttons[0] ? 1 : 0;
    buttons[next]?.focus();
  }
  function navigate(event: KeyboardEvent) {
    if (event.repeat && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      return;
    }
    if (error) return;
    if (confirming) return navigateConfirmation(event);
    let step: number;
    if (event.key === "ArrowDown" || event.key === "ArrowRight") step = 1;
    else if (event.key === "ArrowUp" || event.key === "ArrowLeft") step = -1;
    else return;
    event.preventDefault();
    const next = (items.indexOf(selected) + step + items.length) % items.length;
    group.current?.querySelectorAll("button")[next]?.focus();
  }
  return (
    <div
      ref={group}
      className={confirming ? "native-menu confirmation-dialog" : "native-menu"}
      role={confirming ? "alertdialog" : "toolbar"}
      aria-modal={confirming ? true : undefined}
      aria-label={confirming ? question : "Power menu"}
      aria-orientation={confirming ? undefined : vertical ? "vertical" : "horizontal"}
      data-indicator={prefs.accentIndicator ? prefs.position : undefined}
      data-theme={prefs.theme}
      data-motion={prefs.animations}
      data-closing={exitMs > 0}
      inert={exitMs > 0}
      style={
        {
          "--fill": menuSurface(prefs, acrylicStatus).opacity,
          "--menu-scale": prefs.size / 100,
          "--exit-duration": exitMs + "ms",
          "--count": items.length,
          "--selection": items.indexOf(selected),
        } as CSSProperties
      }
      onKeyDown={navigate}
    >
      <div className="menu-content">
        {error ? (
          <div className="action-error">
            <span role="alert">{error}</span>
            <button
              type="button"
              autoFocus
              onClick={() => {
                pending.current = false;
                setError("");
              }}
            >
              Back
            </button>
          </div>
        ) : confirming ? (
          <>
            <h2>{question}</h2>
            <div className="confirmation-choices">
              <button type="button" data-autofocus autoFocus onClick={() => void activate(confirming, true)}>Yes</button>
              <button type="button" onClick={cancelConfirmation}>Cancel</button>
            </div>
          </>
        ) : (
          <>
            <div className="selection action-highlight" aria-hidden="true" />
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
                  onMouseMove={(event) => {
                    if (id !== selected) event.currentTarget.focus({ preventScroll: true });
                  }}
                  onClick={() => void activate(id)}
                >
                  <Icon size={Math.round((38 * prefs.size) / 100)} />
                  {prefs.labels && <span>{label}</span>}
                </button>
              );
            })}
          </>
        )}
      </div>
    </div>
  );
}

export default function Flyout() {
  const [snapshot, setSnapshot] = useState<MenuSnapshot>();
  // A fresh window stays hidden until React has committed its buttons.
  useEffect(() => {
    if (snapshot?.needsFirstFrame) {
      invoke("flyout_ready", { revision: snapshot.revision }).catch(console.error);
    }
  }, [snapshot]);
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
  return snapshot ? <Buttons key={snapshot.revision} {...snapshot} /> : null;
}
