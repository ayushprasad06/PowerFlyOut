import { useState, type KeyboardEvent } from "react";
import { ExternalLink, Keyboard, Pencil, RotateCcw } from "lucide-react";
import { Row, Switch } from "./Controls";
import { defaults, type PageProps } from "./preferences";

const navigation = [
  { title: "Move between actions", keys: ["←", "↑", "↓", "→"] },
  { title: "Select action", keys: ["Enter"] },
  { title: "Dismiss menu", keys: ["Esc"] },
];

export function Keycaps({ keys }: { keys: string[] }) {
  return (
    <span className="keycaps">
      {keys.map((key) => (
        <kbd key={key}>{key}</kbd>
      ))}
    </span>
  );
}

export function Shortcuts({ prefs, update }: PageProps) {
  const [recording, record] = useState(false);
  const [hint, setHint] = useState("");
  function capture(e: KeyboardEvent<HTMLButtonElement>) {
    if (!recording || e.key === "Tab") return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      record(false);
      return;
    }
    if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;
    const modifiers = [
      e.ctrlKey && "Ctrl",
      e.altKey && "Alt",
      e.shiftKey && "Shift",
      e.metaKey && "Win",
    ].filter((key): key is string => !!key);
    if (!modifiers.length) {
      setHint("Include Ctrl, Alt, Shift or Win.");
      return;
    }
    const key = e.key === " " ? "Space" : e.key.length === 1 ? e.key.toUpperCase() : e.key;
    update({ shortcut: [...modifiers, key] });
    record(false);
  }
  return (
    <>
      <h2>Custom shortcut</h2>
      <div className="row-group">
        <Row icon={Keyboard} label="Enable custom keyboard shortcut">
          <Switch
            label="Enable custom keyboard shortcut"
            on={prefs.shortcutEnabled}
            change={(shortcutEnabled) => update({ shortcutEnabled })}
          />
        </Row>
        <div className="recorder-row">
          <div>
            <strong>Keyboard shortcut</strong>
            <p aria-live="polite">
              {recording ? hint : "Select the keys to record a combination."}
            </p>
          </div>
          <button
            className="fl-btn"
            aria-label="Record keyboard shortcut"
            disabled={!prefs.shortcutEnabled}
            onKeyDown={capture}
            onBlur={() => record(false)}
            onClick={() => {
              setHint("Press a combination. Esc cancels.");
              record(true);
            }}
          >
            {recording ? (
              "Listening…"
            ) : (
              <>
                <Keycaps keys={prefs.shortcut} />
                <Pencil size={13} />
              </>
            )}
          </button>
        </div>
      </div>
      <button
        className="text-btn standalone"
        onClick={() => update({ shortcut: defaults.shortcut })}
      >
        <RotateCcw size={14} /> Restore default shortcut
      </button>
      <h2>Copilot key</h2>
      <div className="info-panel">
        <strong>Native Copilot key integration</strong>
        <p>
          In Windows Settings, go to Bluetooth &amp; devices → Keyboard → Customize Copilot key on
          keyboard → Open an app → PowerFlyOut.
        </p>
        <a className="fl-btn" href="ms-settings:bluetooth">
          Configure in Windows Settings <ExternalLink size={14} />
        </a>
      </div>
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
