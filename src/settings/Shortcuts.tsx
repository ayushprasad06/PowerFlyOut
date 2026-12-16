// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { CircleAlert, CircleCheck, Command, Info, Keyboard, RotateCcw, X } from "lucide-react";
import { Dialog } from "./Controls";
import { defaults, type Preferences } from "./preferences";

const presets = [defaults.shortcut, ["Alt", "Space"], ["Alt", "X"], ["Alt", "P"], ["Ctrl", "Space"]];
const modifiers = ["Ctrl", "Alt", "Shift", "Win"];
const symbols: Record<string, string> = {
  Equal: "=", Minus: "-", BracketLeft: "[", BracketRight: "]", Backslash: "\\",
  Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/", Backquote: "`",
  ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓",
};
const navigation = [
  { title: "Move between actions", keys: ["←", "↑", "↓", "→"] },
  { title: "Select action", keys: ["Enter"] },
  { title: "Dismiss menu", keys: ["Esc"] },
];

export function Keycaps({ keys }: { keys: string[] }) {
  return (
    <span className="keycaps">
      {keys.map((key) => (
        <kbd key={key}>{symbols[key] ?? key}</kbd>
      ))}
    </span>
  );
}

type ShortcutProps = {
  prefs: Preferences;
  busy: boolean;
  error: string;
  change: (keys: string[], enabled: boolean) => Promise<boolean>;
  clearError: () => void;
};

function ShortcutRecorder({ prefs, busy, error, change, clearError, close }: ShortcutProps & {
  close: () => void;
}) {
  const [keys, setKeys] = useState<string[]>([]);
  const [invalid, setInvalid] = useState(false);
  const [ready, setReady] = useState(false);
  const [failed, setFailed] = useState(false);
  const valid = keys.length > 1 && !modifiers.includes(keys[keys.length - 1]) && !invalid;

  function show(next: string[], invalid = false) {
    setKeys(next);
    setInvalid(invalid);
    clearError();
  }

  useEffect(() => {
    let active = true;
    const listener = getCurrentWindow().listen("record-active-shortcut", () => {
      if (active) show(prefs.shortcut);
    });
    listener.then(async () => {
      if (!active) return;
      await invoke("record_shortcut", { recording: true });
      if (active) setReady(true);
    }).catch(() => {
      if (active) setFailed(true);
    });
    return () => {
      active = false;
      void invoke("record_shortcut", { recording: false });
      void listener.then((off) => off()).catch(console.error);
    };
  }, []);

  useEffect(() => {
    function capture(event: KeyboardEvent) {
      // Some layouts report right Alt as AltGraph with an implicit Ctrl.
      const altGraph = event.key === "AltGraph" || event.getModifierState("AltGraph");
      const altKey = event.code === "AltLeft" || event.code === "AltRight" ||
        event.key === "Alt" || event.key === "AltGraph";
      const held = [
        event.ctrlKey && !altGraph && "Ctrl",
        (event.altKey || altGraph || altKey) && "Alt",
        event.shiftKey && "Shift", event.metaKey && "Win",
      ].filter((key): key is string => !!key);
      if (event.key === "Escape") return;
      if (event.key === "Tab" && !event.ctrlKey && !event.altKey && !event.metaKey) return;
      if (!held.length && ["Enter", " "].includes(event.key) && event.target instanceof HTMLButtonElement && !event.repeat) return;
      event.preventDefault();
      event.stopPropagation();
      if (!ready || busy || event.repeat) return;
      if (altKey || ["Control", "Shift", "Meta"].includes(event.key)) {
        show(held);
        return;
      }
      const code = event.code;
      const key = code.replace(/^(Key|Digit)/, "");
      const supported = /^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-9]|2[0-4])|Numpad[0-9])$/.test(code)
        || ["Space", "Tab", "Enter", "Backspace", "Delete", "Insert", "Home", "End", "PageUp", "PageDown"].includes(code)
        || code in symbols;
      show([...held, key || event.key], !held.length || !supported);
    }
    window.addEventListener("keydown", capture, true);
    return () => window.removeEventListener("keydown", capture, true);
  });

  return (
    <Dialog title="Activation shortcut" close={() => { if (!busy) close(); }}>
      <p>Start with Ctrl, Alt, Shift or the Windows key, then press another key.</p>
      <div className="shortcut-input" tabIndex={-1} autoFocus aria-live="polite" data-invalid={invalid}>
        {keys.length ? <Keycaps keys={keys} /> : ready ? "Press a shortcut" : "Waiting for keyboard…"}
      </div>
      <div className="record-tools">
        <button className="text-btn" disabled={busy} onClick={() => show(defaults.shortcut)}>
          <RotateCcw size={15} /> Reset
        </button>
        <button className="text-btn" disabled={busy} onClick={() => show([])}>
          <X size={16} /> Clear
        </button>
      </div>
      {failed && <p role="alert">Could not start recording. Close this dialog and try again.</p>}
      {invalid && <p role="alert">Invalid shortcut. Press a modifier and a supported key.</p>}
      {error && <p role="alert">{error}</p>}
      <div className="dialog-actions shortcut-actions">
        <button className="preview-btn" disabled={!ready || busy || !valid}
          onClick={async () => { if (await change(keys, true)) close(); }}>Save</button>
        <button className="fl-btn" disabled={busy} onClick={close}>Cancel</button>
      </div>
    </Dialog>
  );
}

const statuses = {
  checking: ["Checking configuration…", ""],
  configured: ["Configured", "PowerFlyOut is assigned to the Windows shortcut."],
  unconfigured: ["Not configured", "Set up PowerFlyOut in Windows Settings."],
  unsupported: ["Not supported", "Use a custom shortcut on this Windows version."],
  unknown: ["Status unavailable", "Check the assignment in Windows Settings."],
};

export function useWindowsShortcutStatus() {
  const [status, setStatus] = useState<keyof typeof statuses>("checking");
  useEffect(() => {
    let request = 0;
    function refresh() {
      const id = ++request;
      invoke<keyof typeof statuses>("windows_shortcut_status")
        .then((next) => { if (id === request) setStatus(next); })
        .catch(() => { if (id === request) setStatus("unknown"); });
    }
    refresh();
    window.addEventListener("focus", refresh);
    return () => {
      request++;
      window.removeEventListener("focus", refresh);
    };
  }, []);
  return status;
}

export function WindowsShortcut({ status, banner = false }: {
  status: keyof typeof statuses;
  banner?: boolean;
}) {
  const [failed, setFailed] = useState(false);
  if (banner && status !== "unconfigured") return null;
  const settingsButton = (
    <button className="preview-btn" onClick={() => {
      setFailed(false);
      void invoke("open_keyboard_settings").catch(() => setFailed(true));
    }}>Open Windows Settings</button>
  );
  const fallback = failed && <p role="alert">Open Windows Settings and search for “Customize Copilot key”.</p>;
  const installHint = <p>If PowerFlyOut isn’t listed, install it from the Microsoft Store or use the signed MSIX.</p>;
  if (banner) {
    return (
      <aside className="shortcut-line shortcut-banner">
        <Info size={18} aria-hidden="true" />
        <div className="shortcut-copy">
          <strong>Open PowerFlyOut with Win + C or the Copilot key</strong>
          <p>In Windows Settings, choose “Open an app”, then select PowerFlyOut.</p>
          {installHint}
          {fallback}
        </div>
        {settingsButton}
      </aside>
    );
  }
  const [title, detail] = statuses[status];
  const Icon = status === "configured" ? CircleCheck : status === "unconfigured" ? CircleAlert : Info;
  return (
    <>
      <h2>Windows shortcut {status !== "unsupported" && <span className="shortcut-badge">Recommended</span>}</h2>
      <div className="info-panel shortcut-card">
        <div className="shortcut-line">
          <Keyboard size={21} aria-hidden="true" />
          <div>
            <strong>Native Windows integration</strong>
            <p>Open PowerFlyOut using Win + C or your dedicated Copilot key.</p>
          </div>
        </div>
        <div className="keycaps windows-keys">
          <kbd>Win</kbd> + <kbd>C</kbd> or <kbd>Copilot key</kbd>
        </div>
        <div className="shortcut-line" role="status" data-status={status}>
          <Icon size={18} aria-hidden="true" />
          <div className="shortcut-copy">
            <strong>{title}</strong>
            {detail && <p>{detail}</p>}
            {status === "unconfigured" && installHint}
          </div>
          {status === "configured" && <span className="shortcut-badge">Active</span>}
          {status !== "unsupported" && settingsButton}
        </div>
        {fallback}
      </div>
    </>
  );
}

export function Shortcuts(props: ShortcutProps) {
  const status = useWindowsShortcutStatus();
  const { prefs, busy, change, error, clearError } = props;
  const [recording, record] = useState(false);
  function openRecorder() {
    clearError();
    record(true);
  }
  return (
    <>
      <WindowsShortcut status={status} />
      <h2>Custom shortcut</h2>
      <div className="info-panel shortcut-card">
        <div className="shortcut-line">
          <Command size={20} aria-hidden="true" />
          <div className="shortcut-copy">
            <strong>Keyboard shortcut</strong>
            <p>Use your preferred keyboard combination.</p>
          </div>
          <select aria-label="Keyboard shortcut" disabled={busy}
            value={prefs.shortcutEnabled ? prefs.shortcut.join("+") : "off"}
            onChange={({ target: { value } }) => {
              if (value === "custom") openRecorder();
              else if (value === "off") void change(prefs.shortcut, false);
              else void change(value.split("+"), true);
            }}>
            <option value="off">Off</option>
            {presets.map((keys) => (
              <option key={keys.join("+")} value={keys.join("+")}>{keys.join(" + ")}</option>
            ))}
            {!presets.some((keys) => keys.join("+") === prefs.shortcut.join("+")) &&
              <option value={prefs.shortcut.join("+")}>{prefs.shortcut.join(" + ")}</option>}
            <option value="custom">Custom</option>
          </select>
        </div>
        <div className="shortcut-note">Available on Windows 10 and Windows 11.</div>
      </div>
      {recording ? (
        <ShortcutRecorder {...props} close={() => { clearError(); record(false); }} />
      ) : error && <p role="alert">{error}</p>}
      <h2>Keyboard navigation</h2>
      <div className="row-group">
        {navigation.map(({ title, keys }) => (
          <div key={title} className="key-row">
            <span>{title}</span>
            <Keycaps keys={keys} />
          </div>
        ))}
      </div>
    </>
  );
}
