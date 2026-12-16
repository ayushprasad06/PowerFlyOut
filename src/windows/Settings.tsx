// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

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
  Shapes,
} from "lucide-react";
import {
  getStartup,
  setStartup,
  type StartupStatus,
  getExtraResponsiveness,
  setExtraResponsiveness,
  getMenuSettings,
  setMenuSettings,
  menuFields,
} from "../services/settings";
import { General, About } from "../settings/GeneralAndAbout";
import { feedbackUrl } from "../settings/project";
import { IconPacks } from "../settings/IconPacks";
import { Appearance } from "../settings/Appearance";
import { Dialog, Row, Switch } from "../settings/Controls";

import { PowerMenu } from "../settings/PowerMenu";
import { Shortcuts } from "../settings/Shortcuts";
import { TitleBar } from "../settings/TitleBar";
import { AcrylicContext, defaults, type AcrylicStatus, type Preferences } from "../settings/preferences";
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
    description: "Choose how you open your power menu.",
  },
  {
    name: "Performance",
    icon: Gauge,
    description: "Adjust how PowerFlyOut uses background resources.",
  },
  { name: "Icon Packs", icon: Shapes, description: "" },
  { name: "About", icon: Info, description: "" },
] as const;
type Page = (typeof pages)[number]["name"];
const defaultMenu = menuFields(defaults);

export default function Settings() {
  const [page, setPage] = useState<Page>("General");
  const [prefs, setPrefs] = useState(defaults);
  const [acrylicStatus, setAcrylicStatus] = useState<AcrylicStatus>("unavailable");
  const [loaded, setLoaded] = useState(false);
  const latestPrefs = useRef(defaults);
  const acrylicDefault = useRef(defaults.acrylicEnabled);
  const savedMenu = useRef(defaultMenu);
  const pendingSave = useRef(Promise.resolve());
  const saveRevision = useRef(0);
  const [responsive, setResponsive] = useState<boolean | null>(null);
  const [startup, setStartupStatus] = useState<StartupStatus | null>(null);
  const [startupBusy, setStartupBusy] = useState(false);
  const startupRevision = useRef(0);
  const writingStartup = useRef(false);
  const [shortcutBusy, setShortcutBusy] = useState(false);
  const [shortcutError, setShortcutError] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [dialogError, setDialogError] = useState("");
  const [resetOpen, setResetOpen] = useState(false);
  const content = useRef<HTMLElement>(null);
  const current = pages.find((item) => item.name === page)!;
  function applyPreferences(changes: Partial<Preferences>) {
    latestPrefs.current = { ...latestPrefs.current, ...changes };
    setPrefs(latestPrefs.current);
  }
  useEffect(() => {
    let active = true;
    const settingsWindow = getCurrentWindow();
    settingsWindow
      .show()
      .then(() => {
        if (active) return settingsWindow.setFocus();
      })
      .catch(console.error);
    function refreshStartup() {
      if (writingStartup.current) return;
      const revision = ++startupRevision.current;
      getStartup().then((status) => {
        if (active && revision === startupRevision.current) setStartupStatus(status);
      }).catch((reason) => {
        if (active && revision === startupRevision.current) {
          setStartupStatus(null);
          setError(String(reason));
        }
      });
    }
    refreshStartup();
    window.addEventListener("focus", refreshStartup);
    let receivedAppearance = false;
    const appearance = settingsWindow.listen<AcrylicStatus>("acrylic-changed", ({ payload }) => {
      receivedAppearance = true;
      if (active) setAcrylicStatus(payload);
    });
    const initialMenu = appearance.catch(console.error).then(getMenuSettings);
    Promise.all([initialMenu, invoke<[string, boolean, boolean]>("get_shortcut")])
      .then(([{ prefs: menu, acrylicStatus, defaultAcrylicEnabled }, [keys, enabled, registered]]) => {
        if (!active) return;
        if (!receivedAppearance) setAcrylicStatus(acrylicStatus);
        acrylicDefault.current = defaultAcrylicEnabled;
        savedMenu.current = menu;
        applyPreferences({ ...menu, shortcut: keys.split("+"), shortcutEnabled: registered });
        if (enabled && !registered) {
          setShortcutError(`Windows couldn't register ${keys}. Enable the shortcut to retry or choose another combination.`);
        }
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
      appearance.then((unlisten) => unlisten()).catch(console.error);
      window.removeEventListener("focus", refreshStartup);
    };
  }, []);
  useEffect(() => {
    content.current?.scrollTo(0, 0);
  }, [page]);
  function update(changes: Partial<Preferences>) {
    applyPreferences(changes);
    if (!Object.keys(changes).some((key) => key in savedMenu.current)) return;
    const menu = menuFields(latestPrefs.current);
    const revision = ++saveRevision.current;
    pendingSave.current = pendingSave.current.then(async () => {
      if (revision !== saveRevision.current) return;
      try {
        savedMenu.current = (await setMenuSettings(menu)).prefs;
        setError("");
      } catch (reason) {
        setError(String(reason));
        // A native window update can fail after the preference was saved.
        savedMenu.current = await getMenuSettings()
          .then((s) => s.prefs)
          .catch(() => savedMenu.current);
      }
      if (revision === saveRevision.current) {
        applyPreferences(savedMenu.current);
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
  async function changeStartup(enabled: boolean) {
    writingStartup.current = true;
    ++startupRevision.current;
    setStartupBusy(true);
    try {
      const status = await setStartup(enabled);
      setStartupStatus(status);
      if (status.enabled !== enabled) throw new Error(status.message ?? "Windows declined the startup change.");
      setError("");
      return true;
    } catch (reason) {
      setError(String(reason));
      setStartupStatus(await getStartup().catch(() => null));
      return false;
    } finally {
      writingStartup.current = false;
      setStartupBusy(false);
    }
  }
  async function changeShortcut(shortcut: string[], enabled: boolean) {
    setShortcutBusy(true);
    try {
      await invoke("set_shortcut", { keys: shortcut.join("+"), enabled });
      applyPreferences({ shortcut, shortcutEnabled: enabled });
      setShortcutError("");
      return true;
    } catch (reason) {
      setShortcutError(String(reason));
      return false;
    } finally {
      setShortcutBusy(false);
    }
  }
  async function reset() {
    if (!(await changeShortcut(defaults.shortcut, true))) {
      setDialogError("Could not register Alt + Q. Check Shortcuts for details.");
      return;
    }
    if (!(await changeStartup(true))) {
      setDialogError("Could not turn on Launch at startup. Check General for details.");
      return;
    }
    if (responsive !== false && !(await changePerformance(false))) {
      setDialogError("Could not reset Extra Responsiveness. Check Performance for details.");
      return;
    }
    update({ ...defaults, acrylicEnabled: acrylicDefault.current });
    setError("");
    setResetOpen(false);
  }
  async function previewMenu() {
    try {
      await pendingSave.current;
      await invoke("preview_flyout");
    } catch (reason) {
      setError(String(reason));
    }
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
            title="Preview Power Menu"
            onClick={previewMenu}
          >
            <PanelTopOpen size={16} />
            <span>Preview Menu</span>
          </button>
          <a
            className="nav-item"
            aria-label="Give feedback"
            title="Give feedback"
            href={feedbackUrl}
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
          <AcrylicContext.Provider value={acrylicStatus}>
          <div className="page-inner" key={page} inert={!loaded}>
            <div className="page-title">
              <h1>{page}</h1>
              {page !== "General" && current.description && <p>{current.description}</p>}
            </div>
            {loaded && page === "General" && (
              <General
                {...props}
                openShortcuts={() => setPage("Shortcuts")}
                startup={startup}
                startupBusy={startupBusy}
                changeStartup={changeStartup}
                reset={() => {
                  setDialogError("");
                  setResetOpen(true);
                }}
              />
            )}
            {page === "Appearance" && <Appearance {...props} />}
            {page === "Power Menu" && <PowerMenu {...props} />}
            {loaded && page === "Shortcuts" && <Shortcuts
              prefs={prefs}
              busy={shortcutBusy}
              error={shortcutError}
              change={changeShortcut}
              clearError={() => setShortcutError("")}
            />}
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
                          &asymp; {value ? "95" : "5"} <small>MB</small>
                        </strong>
                      </div>
                    ))}
                  </div>
                  <p>Approximate averages. Usage varies by system.</p>
                </div>
              </>
            )}
            {page === "Icon Packs" && <IconPacks />}
            {page === "About" && <About />}
          </div>
          </AcrylicContext.Provider>
          {page === "General" && shortcutError && <p role="alert">{shortcutError}</p>}
          {error && <p role="alert">{error}</p>}
        </main>
      </div>
      {resetOpen && (
        <Dialog
          title="Reset all settings?"
          close={() => {
            if (!busy && !startupBusy && !shortcutBusy) setResetOpen(false);
          }}
        >
          <p>
            Launch at startup will turn on, Extra Responsiveness will turn off, and all other settings will return to their defaults.
          </p>
          {dialogError && <p role="alert">{dialogError}</p>}
          <div className="dialog-actions">
            <button className="fl-btn" autoFocus disabled={busy || startupBusy || shortcutBusy} onClick={() => setResetOpen(false)}>
              Cancel
            </button>
            <button className="preview-btn" disabled={busy || startupBusy || shortcutBusy} onClick={() => void reset()}>
              Reset all settings
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}
