// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import {
  AppWindow,
  ArrowUpRight,
  CodeXml,
  FileText,
  Flag,
  Globe,
  RotateCcw,
  Scale,
  ShieldCheck,
} from "lucide-react";
import type { StartupStatus } from "../services/settings";
import logo from "../../src-tauri/icons/128x128.png";
import { version } from "../../package.json";
import { SupportLinks } from "./IconPacks";
import { MenuPreview } from "./MenuPreview";
import { Row, Switch } from "./Controls";
import { Keycaps, useWindowsShortcutStatus, WindowsShortcut } from "./Shortcuts";
import type { PageProps } from "./preferences";
import { bugReportUrl, documents, github, linkedin, repository, website } from "./project";

export function About() {
  return (
    <>
      <div className="info-panel about-brand">
        <img src={logo} alt="" />
        <div>
          <h2>PowerFlyOut</h2>
          <p>Open the Windows 11 power menu from your keyboard or system tray.</p>
        </div>
        <span>Version {version}</span>
      </div>

      <h2>Developer</h2>
      <div className="info-panel developer">
        <strong>Ayush Prasad</strong>
        <div className="profile-links">
          <a className="fl-btn" href={github} target="_blank" rel="noreferrer">
            GitHub <ArrowUpRight size={15} />
          </a>
          <a className="fl-btn" href={linkedin} target="_blank" rel="noreferrer">
            LinkedIn <ArrowUpRight size={15} />
          </a>
        </div>
      </div>

      <h2>Project links</h2>
      <div className="row-group">
        <a className="link-row" href={website} target="_blank" rel="noreferrer">
          <Globe /> Official website <ArrowUpRight />
        </a>
        <a className="link-row" href={repository} target="_blank" rel="noreferrer">
          <CodeXml /> Source code <ArrowUpRight />
        </a>
        <a className="link-row" href={bugReportUrl} target="_blank" rel="noreferrer">
          <Flag /> Report an issue <ArrowUpRight />
        </a>
      </div>

      <h2>Legal information</h2>
      <div className="row-group">
        <a className="link-row" href={documents + "LICENSE"} target="_blank" rel="noreferrer">
          <Scale /> Software license <ArrowUpRight />
        </a>
        <a className="link-row" href={documents + "THIRD_PARTY_NOTICES.txt"} target="_blank" rel="noreferrer">
          <FileText /> Third-party licenses <ArrowUpRight />
        </a>
        <a className="link-row" href={documents + "PRIVACY.md"} target="_blank" rel="noreferrer">
          <ShieldCheck /> Privacy policy <ArrowUpRight />
        </a>
        <a className="link-row" href={documents + "SOURCE.md"} target="_blank" rel="noreferrer">
          <CodeXml /> Corresponding source <ArrowUpRight />
        </a>
      </div>

      <h2>Support development</h2>
      <p className="support-note">
        PowerFlyOut is free and open source. If you enjoy using it, you can support future updates.
      </p>
      <SupportLinks />
      <footer className="about-footer">
        Copyright © 2026 Ayush Prasad. Licensed under GNU GPL v3.
      </footer>
    </>
  );
}

export function General({ prefs, update, reset, startup, startupBusy, changeStartup, openShortcuts }: PageProps & {
  openShortcuts: () => void;
  reset: () => void;
  startup: StartupStatus | null;
  startupBusy: boolean;
  changeStartup: (enabled: boolean) => void;
}) {
  const status = useWindowsShortcutStatus();
  const shortcuts = status === "configured" ? [["Win", "C"], ["Copilot key"]] : [];
  if (prefs.shortcutEnabled) shortcuts.push(prefs.shortcut);
  const emptyLabel = status === "checking" ? "Checking…" : status === "unknown" ? "Status unavailable" : "Off";
  return (
    <div className="general-grid">
      <div className="general-summary">
        <img src={logo} alt="" />
        <div>
          <strong>PowerFlyOut</strong>
          <p>Version {version}</p>
        </div>
        <button className="shortcut-summary" onClick={openShortcuts} title="Open Shortcuts"
          aria-label={`Activation shortcuts: ${shortcuts.map(keys => keys.join(" + ")).join(", ") || emptyLabel}. Open Shortcuts`}>
          <strong>Activation shortcuts</strong>
          {shortcuts.length ? (
            <span className="activation-keys">
              {shortcuts.map((keys, index) => <Keycaps key={index} keys={keys} />)}
            </span>
          ) : <span className="shortcut-empty">{emptyLabel}</span>}
        </button>
      </div>
      <WindowsShortcut status={status} banner />
      <MenuPreview prefs={prefs} />
      <section className="row-group startup-card">
        <h2>Startup &amp; shutdown</h2>
        <Row
          icon={AppWindow}
          label="Launch at startup"
          description={startup?.message ?? "Start PowerFlyOut silently in the background when signing in to Windows."}
        >
          <Switch
            label="Launch at startup"
            on={startup?.enabled ?? false}
            disabled={!startup || startupBusy || Boolean(startup.message)}
            change={changeStartup}
          />
        </Row>
        <Row
          icon={ShieldCheck}
          label="Confirm before shutdown"
          description="Ask for confirmation before shutting down your PC."
        >
          <Switch
            label="Confirm before shutdown"
            on={prefs.confirm}
            change={(confirm) => update({ confirm })}
          />
        </Row>
        <Row
          icon={ShieldCheck}
          label="Confirm before restart"
          description="Ask for confirmation before restarting your PC."
        >
          <Switch
            label="Confirm before restart"
            on={prefs.confirmRestart}
            change={(confirmRestart) => update({ confirmRestart })}
          />
        </Row>
      </section>
      <section className="row-group">
        <h2>Preferences</h2>
        <Row
          icon={RotateCcw}
          label="Reset all settings"
          description="Restore PowerFlyOut to its default settings."
        >
          <button className="fl-btn" onClick={reset}>
            Reset
          </button>
        </Row>
      </section>
    </div>
  );
}
