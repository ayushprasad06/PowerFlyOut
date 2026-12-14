import {
  AppWindow,
  ArrowUpRight,
  Coffee,
  CodeXml,
  Flag,
  RotateCcw,
  ShieldCheck,
  UserRound,
} from "lucide-react";
import type { StartupStatus } from "../services/settings";
import logo from "../../src-tauri/icons/128x128.png";
import { version } from "../../package.json";
import { MenuPreview } from "./MenuPreview";
import { Row, Switch } from "./Controls";
import { Keycaps } from "./Shortcuts";
import type { PageProps } from "./preferences";
import { repository } from "./project";

export function About() {
  return (
    <>
      <div className="about-brand">
        <img src={logo} alt="PowerFlyOut logo" />
        <div>
          <h2>PowerFlyOut</h2>
          <p>Version {version}</p>
        </div>
      </div>
      <p className="about-description">
        A lightweight power menu for Windows 11. Access your power actions from the keyboard or
        system tray.
      </p>
      <h2>Developer</h2>
      <div className="info-panel developer">
        <UserRound size={19} /> Ayush Prasad
      </div>
      <h2>Project links</h2>
      <div className="row-group">
        <a className="link-row" href={repository} target="_blank" rel="noreferrer">
          <CodeXml />
          Source Code
          <ArrowUpRight />
        </a>
        <a className="link-row" href={repository + "/issues"} target="_blank" rel="noreferrer">
          <Flag />
          Report an Issue
          <ArrowUpRight />
        </a>
      </div>
      <div className="pending-links" aria-label="Profiles coming later">
        {["GitHub", "LinkedIn", "Buy Me a Coffee"].map((name) => (
          <span key={name} title="Link coming later">
            {name === "Buy Me a Coffee" && <Coffee size={13} />} {name}
          </span>
        ))}
      </div>
    </>
  );
}

export function General({ prefs, update, reset, startup, startupBusy, changeStartup }: PageProps & {
  reset: () => void;
  startup: StartupStatus | null;
  startupBusy: boolean;
  changeStartup: (enabled: boolean) => void;
}) {
  return (
    <div className="general-grid">
      <div className="general-summary">
        <img src={logo} alt="" />
        <div>
          <strong>PowerFlyOut</strong>
          <p>Version {version}</p>
        </div>
        <div className="shortcut-summary">
          <strong>Activation shortcut</strong>
          {prefs.shortcutEnabled ? <Keycaps keys={prefs.shortcut} /> : <p>Off</p>}
        </div>
      </div>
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
