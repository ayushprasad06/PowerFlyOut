// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useContext, type CSSProperties } from "react";
import { Monitor } from "lucide-react";
import { AcrylicContext, actions, menuSurface, type Preferences } from "./preferences";

export function MenuPreview({ prefs }: { prefs: Preferences }) {
  const surface = menuSurface(prefs, useContext(AcrylicContext));
  const items = prefs.order.filter((id) => prefs.visible.includes(id));
  const vertical = prefs.position === "Left" || prefs.position === "Right";
  return (
    <div className="preview-frame">
      <div className="preview-caption">
        <span>
          <Monitor size={14} /> Power menu preview
        </span>
        <small>
          {items.length} {items.length === 1 ? "action" : "actions"}
        </small>
      </div>
      <div className={`preview-screen position-${prefs.position.toLowerCase()}`}>
        <div className="wallpaper" aria-hidden="true">
          {[0, 1, 2, 3, 4, 5].map((i) => (
            <i key={i} style={{ "--i": i } as CSSProperties} />
          ))}
        </div>
        <div
          data-indicator={prefs.accentIndicator ? prefs.position : undefined}
          className={`mini-flyout ${vertical ? "vertical" : ""}`}
          data-acrylic={surface.acrylic}
          style={
            { "--opacity": surface.opacity, zoom: prefs.size / 100 } as CSSProperties
          }
        >
          {items.map((id) => {
            const { icon: Icon, label } = actions[id];
            const className = id === prefs.highlighted ? "mini-action action-highlight" : "mini-action";
            return (
              <span key={id} className={className} aria-label={label}>
                <Icon size={19} />
                {prefs.labels && <small>{label}</small>}
              </span>
            );
          })}
        </div>
      </div>
    </div>
  );
}
