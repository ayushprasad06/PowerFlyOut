// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { Blend, Check, Highlighter, Monitor, Moon, Sparkles, Sun, Type } from "lucide-react";
import { Row, Switch } from "./Controls";
import { MenuPreview } from "./MenuPreview";
import type { PageProps } from "./preferences";

const themes = [
  { name: "Light", icon: Sun },
  { name: "Dark", icon: Moon },
  { name: "System", icon: Monitor },
] as const;

export function Appearance({ prefs, update }: PageProps) {
  const preset = [15, 50, 85].includes(prefs.transparency) ? prefs.transparency : "custom";
  return (
    <>
      <h2>Theme</h2>
      <div className="theme-grid" role="group" aria-label="Theme">
        {themes.map(({ name, icon: Icon }) => (
          <button
            key={name}
            className="theme-card"
            aria-pressed={prefs.theme === name}
            onClick={() => update({ theme: name })}
          >
            <span aria-hidden="true" className={"theme-art " + name.toLowerCase()}>
              <i />
              <i />
              <i />
            </span>
            <span className="theme-name">
              <Icon size={14} />
              {name}
              {prefs.theme === name && <Check size={15} />}
            </span>
          </button>
        ))}
      </div>
      <h2>Menu appearance</h2>
      <div className="row-group">
        <Row icon={Blend} label="Transparency">
          <div className="range-wrap">
            <select
              aria-label="Transparency preset"
              value={preset}
              onChange={(event) => update({ transparency: Number(event.target.value) })}
            >
              <option value={15}>Low</option>
              <option value={50}>Medium</option>
              <option value={85}>High</option>
              {preset === "custom" && (
                <option value="custom" disabled>
                  Custom
                </option>
              )}
            </select>
            <input
              type="range"
              min="0"
              max="100"
              aria-label="Transparency"
              value={prefs.transparency}
              onChange={(e) => update({ transparency: Number(e.target.value) })}
            />
            <output>{prefs.transparency}%</output>
          </div>
        </Row>
        <Row icon={Type} label="Show button labels">
          <Switch
            label="Show button labels"
            on={prefs.labels}
            change={(labels) => update({ labels })}
          />
        </Row>
        <Row
          icon={Highlighter}
          label="Accent indicator"
          description="Show an accent-colored indicator on the highlighted power action."
        >
          <Switch
            label="Accent indicator"
            on={prefs.accentIndicator}
            change={(accentIndicator) => update({ accentIndicator })}
          />
        </Row>
        <Row icon={Sparkles} label="Animations">
          <Switch
            label="Animations"
            on={prefs.animations}
            change={(animations) => update({ animations })}
          />
        </Row>
      </div>
      <MenuPreview prefs={prefs} />
    </>
  );
}
