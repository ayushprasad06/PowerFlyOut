import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Activity,
  Check,
  Gauge,
  Info,
  Keyboard,
  ListOrdered,
  Palette,
  MessagesSquare,
  PanelTopOpen,
  Settings2,
} from "lucide-react";
import {
  getExtraResponsiveness,
  setExtraResponsiveness,
  getMenuSettings,
  setMenuSettings,
  menuFields,
} from "../services/settings";
import { General, About } from "../settings/GeneralAndAbout";
import { repository } from "../settings/project";
import { Appearance } from "../settings/Appearance";
import { Dialog, Row, Switch } from "../settings/Controls";

import { PowerMenu } from "../settings/PowerMenu";
import { Shortcuts } from "../settings/Shortcuts";
import { TitleBar } from "../settings/TitleBar";
import { defaults, type Preferences } from "../settings/preferences";
import "../settings/settings.css";

const pages = [
  {
    name: "General",
    icon: Settings2,
    description: "Manage startup, shutdown, and application preferences.",
  },
  {
    name: "Appearance",
    icon: Palette,
    description: "Personalize the look and feel of your power menu.",
  },
  {
    name: "Power Menu",
    icon: ListOrdered,
    description: "Choose your actions and where the menu appears.",
  },
  {
    name: "Shortcuts",
    icon: Keyboard,
    description: "Choose how you open and navigate the power menu.",
  },
  {
    name: "Performance",
    icon: Gauge,
    description: "Adjust how PowerFlyOut uses background resources.",
  },
  { name: "About", icon: Info, description: "Application information and project links." },
] as const;
type Page = (typeof pages)[number]["name"];
export default function Settings() {
  const [page, setPage] = useState<Page>("General");
  const [prefs, setPrefs] = useState(defaults);
  const [loaded, setLoaded] = useState(false);
  const draft = useRef(defaults);
  const saved = useRef(menuFields(defaults));
  const pending = useRef(Promise.resolve());
  const sequence = useRef(0);
  const [responsive, setResponsive] = useState<boolean | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [dialogError, setDialogError] = useState("");
  const [dialog, showDialog] = useState<"reset" | null>(null);
  const content = useRef<HTMLElement>(null);
  const current = pages.find((item) => item.name === page)!;
  useEffect(() => {
    let active = true;
    const settingsWindow = getCurrentWindow();
    settingsWindow
      .show()
      .then(() => {
        if (active) return settingsWindow.setFocus();
      })
      .catch(console.error);
    getMenuSettings()
      .then(({ prefs: menu }) => {
        if (!active) return;
        saved.current = menu;
        draft.current = { ...draft.current, ...menu };
        setPrefs(draft.current);
        setLoaded(true);
      })
      .catch((reason) => {
        if (active) setError(String(reason));
      });
    getExtraResponsiveness()
      .then((value) => {
        if (active) setResponsive(value);
      })
      .catch((reason) => {
        if (active) setError(String(reason));
      });
    return () => {
      active = false;
    };
  }, []);
  useEffect(() => {
    content.current?.scrollTo(0, 0);
  }, [page]);
  function update(changes: Partial<Preferences>) {
    draft.current = { ...draft.current, ...changes };
    setPrefs(draft.current);
    if (!Object.keys(changes).some((key) => key in saved.current)) return;
    const menu = menuFields(draft.current);
    const ticket = ++sequence.current;
    pending.current = pending.current.then(async () => {
      if (ticket !== sequence.current) return;
      try {
        saved.current = (await setMenuSettings(menu)).prefs;
        setError("");
      } catch (reason) {
        setError(String(reason));
        // A native window update can fail after the preference was saved.
        saved.current = await getMenuSettings()
          .then((s) => s.prefs)
          .catch(() => saved.current);
      }
      if (ticket === sequence.current) {
        draft.current = { ...draft.current, ...saved.current };
        setPrefs(draft.current);
      }
    });
  }
  async function changePerformance(value: boolean) {
    setBusy(true);
    setError("");
    try {
      await setExtraResponsiveness(value);
      setResponsive(value);
      return true;
    } catch (reason) {
      setError(String(reason));
      return false;
    } finally {
      setBusy(false);
    }
  }
  async function reset() {
    if (responsive !== false && !(await changePerformance(false))) {
      setDialogError("Could not reset Extra Responsiveness. Check Performance for details.");
      return;
    }
    update(defaults);
    setError("");
    showDialog(null);
  }
  const props = { prefs, update };
  return (
    <div
      className="settings-shell"
      data-theme={prefs.theme.toLowerCase()}
      data-motion={prefs.animations}
    >
      <TitleBar />
      <aside className="sidebar">
        <nav aria-label="Settings pages">
          {pages.map(({ name, icon: Icon }) => (
            <button
              key={name}
              className={"nav-item" + (name === "About" ? " about-nav" : "")}
              aria-label={name}
              title={name}
              aria-current={page === name ? "page" : undefined}
              onClick={() => setPage(name)}
            >
              <Icon size={16} />
              <span>{name}</span>
            </button>
          ))}
          <button
            className="nav-item"
            aria-label="Preview Power Menu"
            title="Preview Power Menu"
            onClick={() => {
              void pending.current
                .then(() => invoke("preview_flyout"))
                .catch((reason) => setError(String(reason)));
            }}
          >
            <PanelTopOpen size={16} />
            <span>Preview Power Menu</span>
          </button>
          <a
            className="nav-item"
            aria-label="Give feedback"
            title="Give feedback"
            href={repository + "/issues/new"}
            target="_blank"
            rel="noreferrer"
          >
            <MessagesSquare size={16} />
            <span>Give feedback</span>
          </a>
        </nav>
      </aside>
      <div className="settings-body">
        <main ref={content} className="settings-scroll" aria-label={page + " settings"}>
          <div className="page-inner" key={page} inert={!loaded}>
            <div className="page-title">
              <h1>{page}</h1>
              {page !== "General" && <p>{current.description}</p>}
            </div>
            {page === "General" && (
              <General
                {...props}
                reset={() => {
                  setDialogError("");
                  showDialog("reset");
                }}
              />
            )}
            {page === "Appearance" && <Appearance {...props} />}
            {page === "Power Menu" && <PowerMenu {...props} />}
            {page === "Shortcuts" && <Shortcuts {...props} />}
            {page === "Performance" && (
              <>
                <h2>Background memory</h2>
                <div className="row-group">
                  <Row
                    icon={Activity}
                    label="Extra Responsiveness"
                    description="Keep the power menu loaded in memory for faster opening."
                  >
                    <Switch
                      label="Extra Responsiveness"
                      on={responsive ?? false}
                      disabled={busy || responsive === null}
                      change={(value) => void changePerformance(value)}
                    />
                  </Row>
                </div>
                <div className="memory-card">
                  <h2>Typical background memory</h2>
                  <div className="memory-options">
                    {[false, true].map((value) => (
                      <div className={value === responsive ? "active" : ""} key={String(value)}>
                        <span>
                          {value ? "On" : "Off"}
                          {value === responsive && <Check size={14} />}
                        </span>
                        <strong>
                          ≈ {value ? "95" : "5"} <small>MB</small>
                        </strong>
                      </div>
                    ))}
                  </div>
                  <p>Approximate averages. Usage varies by system.</p>
                </div>
              </>
            )}
            {page === "About" && <About />}
          </div>
          {error && <p role="alert">{error}</p>}
        </main>
      </div>
      {dialog === "reset" && (
        <Dialog
          title="Reset all settings?"
          close={() => {
            if (!busy) showDialog(null);
          }}
        >
          <p>
            Your settings will return to their defaults, including turning off Extra Responsiveness.
          </p>
          {dialogError && <p role="alert">{dialogError}</p>}
          <div className="dialog-actions">
            <button className="fl-btn" autoFocus disabled={busy} onClick={() => showDialog(null)}>
              Cancel
            </button>
            <button className="preview-btn" disabled={busy} onClick={() => void reset()}>
              Reset all settings
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
