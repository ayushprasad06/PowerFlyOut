// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ExternalLink, Info, Keyboard, Pencil, RotateCcw, X } from "lucide-react";
import { Dialog, Row, Switch } from "./Controls";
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

export function Shortcuts(props: ShortcutProps) {
  const { prefs, busy, change, error, clearError } = props;
  const [recording, record] = useState(false);
  const selected = presets.find((keys) => keys.join("+") === prefs.shortcut.join("+"));
  const disabled = busy || (!prefs.shortcutEnabled && !error);
  function openRecorder() {
    clearError();
    record(true);
  }
  return (
    <>
      <h2>Activation shortcut</h2>
      <div className="row-group">
        <Row icon={Keyboard} label="Enable keyboard shortcut">
          <Switch label="Enable keyboard shortcut" on={prefs.shortcutEnabled} disabled={busy}
            change={(enabled) => void change(prefs.shortcut, enabled)} />
        </Row>
        <div className="recorder-row">
          <Keycaps keys={prefs.shortcut} />
          <div className="shortcut-picker">
            <select aria-label="Activation shortcut" disabled={disabled}
              value={selected?.join("+") ?? "custom"}
              onChange={(event) => {
                if (event.target.value === "custom") openRecorder();
                else void change(event.target.value.split("+"), true);
              }}>
              {presets.map((keys) => (
                <option key={keys.join("+")} value={keys.join("+")}>
                  {keys.join(" + ")}{keys === defaults.shortcut ? " (Default)" : ""}
                </option>
              ))}
              <option value="custom">Custom</option>
            </select>
            <button className="fl-btn" aria-label="Record custom shortcut" title="Record custom shortcut"
              disabled={disabled} onClick={openRecorder}><Pencil size={15} /></button>
          </div>
        </div>
      </div>
      {recording ? (
        <ShortcutRecorder {...props} close={() => { clearError(); record(false); }} />
      ) : error && <p role="alert">{error}</p>}
      <h2>Copilot key</h2>
      <div className="info-panel">
        <strong>Native Copilot key integration</strong>
        <p>
          In Windows Settings, go to Bluetooth &amp; devices → Keyboard → Customize Copilot key on
          keyboard → Open an app → PowerFlyOut.
        </p>
        <a className="fl-btn" href="ms-settings:personalization-textinput-copilot-hardwarekey">
          Configure in Windows Settings <ExternalLink size={14} />
        </a>
      </div>
      <p className="copilot-requirements">
        <Info size={15} aria-hidden="true" />
        Requires a dedicated Copilot key and PowerFlyOut installed from the Microsoft Store or an
        MSIX package.
      </p>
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
