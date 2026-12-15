// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useContext, useEffect, useState } from "react";
import { Blend, Check, CircleAlert, Highlighter, Layers, Monitor, Moon, Sparkles, Sun, Type } from "lucide-react";
import { Dialog, Row, Switch } from "./Controls";
import { MenuPreview } from "./MenuPreview";
import { AcrylicContext, menuSurface, type AcrylicStatus, type PageProps } from "./preferences";

const blurWarning: Record<Exclude<AcrylicStatus, "available">, string> = {
  energySaver: "Turn off Energy Saver in Windows Settings to use it.",
  transparencyOff: "Turn on Transparency effects in Windows Settings to use it.",
  both: "Turn off Energy Saver and turn on Transparency effects in Windows Settings to use it.",
  highContrast: "The menu uses a solid background while a contrast theme is active.",
  unavailable: "The menu is using standard transparency.",
};

const themes = [
  { name: "Light", icon: Sun },
  { name: "Dark", icon: Moon },
  { name: "System", icon: Monitor },
] as const;

export function Appearance({ prefs, update }: PageProps) {
  const status = useContext(AcrylicContext);
  const [confirmOff, setConfirmOff] = useState(false);
  const { acrylic, level } = menuSurface(prefs, status);
  useEffect(() => {
    if (!acrylic) setConfirmOff(false);
  }, [acrylic]);
  const levels = acrylic ? [15, 50, 85] : [17, 57, 86];
  const preset = levels.includes(level) ? level : "custom";
  const setLevel = (value: number) =>
    update(acrylic ? { transparency: value } : { standardTransparency: value });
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
      {status !== "available" && (
        <div className="acrylic-warning" role="status">
          <CircleAlert size={18} aria-hidden="true" />
          <span>Acrylic blur is unavailable. {blurWarning[status]}</span>
        </div>
      )}
      <div className="row-group">
        <Row icon={Blend} label="Transparency">
          <div className="range-wrap">
            <select
              aria-label="Transparency preset"
              value={preset}
              disabled={status === "highContrast"}
              onChange={(event) => setLevel(Number(event.target.value))}
            >
              <option value={levels[0]}>Low</option>
              <option value={levels[1]}>Medium</option>
              <option value={levels[2]}>High</option>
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
              value={level}
              disabled={status === "highContrast"}
              onChange={(e) => setLevel(Number(e.target.value))}
            />
            <output>{level}%</output>
          </div>
        </Row>
        <Row
          icon={Layers}
          label={<>Acrylic blur <span className="shortcut-badge">Recommended</span></>}
          description="Blur the background behind the power menu."
        >
          <Switch
            label="Acrylic blur"
            on={acrylic}
            disabled={status !== "available"}
            change={(on) => on ? update({ acrylicEnabled: true }) : setConfirmOff(true)}
          />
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
      {confirmOff && (
        <Dialog title="Turn off Acrylic blur?" close={() => setConfirmOff(false)}>
          <p>
            The developer recommends keeping Acrylic blur on. Turning it off will
            switch the power menu to standard transparency.
          </p>
          <div className="dialog-actions">
            <button className="fl-btn" onClick={() => {
              update({ acrylicEnabled: false });
              setConfirmOff(false);
            }}>Yes</button>
            <button className="preview-btn" data-default onClick={() => setConfirmOff(false)}>No</button>
          </div>
        </Dialog>
      )}
    </>
  );
}
