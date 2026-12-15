// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useState } from "react";
import { Focus, GripVertical, Maximize, RotateCcw } from "lucide-react";
import { Row, Switch } from "./Controls";
import {
  actions,
  defaultOrder,
  menuSizes,
  positions,
  type Action,
  type PageProps,
} from "./preferences";

function reorder(order: Action[], from: Action, to: Action) {
  const result = order.filter((item) => item !== from);
  result.splice(order.indexOf(to), 0, from);
  return result;
}

export function PowerMenu({ prefs, update }: PageProps) {
  const [dragged, setDragged] = useState<Action | null>(null);
  const [over, setOver] = useState<Action | null>(null);
  useEffect(() => {
    if (!dragged) return;
    function target(event: PointerEvent) {
      return document
        .elementFromPoint(event.clientX, event.clientY)
        ?.closest<HTMLElement>("[data-action]")?.dataset.action as Action | undefined;
    }
    function cancel() {
      setDragged(null);
      setOver(null);
    }
    function track(event: PointerEvent) {
      if (event.isPrimary) setOver(target(event) ?? null);
    }
    function drop(event: PointerEvent) {
      if (!event.isPrimary) return;
      const to = target(event);
      if (dragged && to && to !== dragged) update({ order: reorder(prefs.order, dragged, to) });
      cancel();
    }
    window.addEventListener("pointermove", track);
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("blur", cancel);
    return () => {
      window.removeEventListener("pointermove", track);
      window.removeEventListener("pointerup", drop);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("blur", cancel);
    };
  }, [dragged, prefs.order, update]);
  function setVisibility(id: Action, enabled: boolean) {
    const visible = enabled ? [...prefs.visible, id] : prefs.visible.filter((item) => item !== id);
    if (!visible.length) return;
    update({
      visible,
      highlighted: visible.includes(prefs.highlighted)
        ? prefs.highlighted
        : prefs.order.find((item) => visible.includes(item))!,
    });
  }
  return (
    <>
      <div className="row-group">
        <Row icon={Maximize} label="Power menu size">
          <select
            aria-label="Power menu size"
            value={prefs.size}
            onChange={(e) => update({ size: Number(e.target.value) })}
          >
            {menuSizes.map(({ label, percent }) => (
              <option key={percent} value={percent}>
                {label}
              </option>
            ))}
          </select>
        </Row>
        <Row icon={Focus} label="Default highlighted action">
          <select
            aria-label="Default highlighted action"
            value={prefs.highlighted}
            onChange={(e) => update({ highlighted: e.target.value as Action })}
          >
            {prefs.order
              .filter((id) => prefs.visible.includes(id))
              .map((id) => (
                <option key={id} value={id}>
                  {actions[id].label}
                </option>
              ))}
          </select>
        </Row>
      </div>
      <h2>Power menu position</h2>
      <div className="position-picker">
        <div className="monitor-model" aria-label="Select a screen position">
          {positions.map((pos) => (
            <button
              key={pos}
              aria-label={pos + " position"}
              title={pos}
              aria-pressed={prefs.position === pos}
              className={"dock dock-" + pos.toLowerCase()}
              onClick={() => update({ position: pos })}
            >
              <i />
              <i />
              <i />
            </button>
          ))}
        </div>
        <div>
          <strong>{prefs.position}</strong>
          <p>{["Left", "Right"].includes(prefs.position) ? "Vertical" : "Horizontal"} menu</p>
        </div>
      </div>
      <div className="section-heading">
        <h2>Menu actions</h2>
        <button className="text-btn" onClick={() => update({ order: defaultOrder })}>
          <RotateCcw size={13} /> Restore order
        </button>
      </div>
      <p className="section-note">
        Drag a handle or use its ↑ and ↓ keys to reorder. Keep at least one action visible.
      </p>
      <div className="row-group">
        {prefs.order.map((id, index) => {
          const { icon: Icon, label } = actions[id];
          return (
            <div
              key={id}
              data-action={id}
              className={`action-row ${dragged === id ? "dragging" : ""} ${over === id && id !== dragged ? "drop-target" : ""}`}
            >
              <button
                className="grip"
                aria-label={"Move " + label}
                title={"Move " + label + " (↑ / ↓)"}
                onPointerDown={(e) => {
                  if (e.button !== 0 || !e.isPrimary) return;
                  setDragged(id);
                }}
                onKeyDown={(e) => {
                  if (e.key === "ArrowUp" || e.key === "ArrowDown") {
                    e.preventDefault();
                    const to = prefs.order[index + (e.key === "ArrowUp" ? -1 : 1)];
                    if (to) update({ order: reorder(prefs.order, id, to) });
                  }
                }}
              >
                <GripVertical size={16} />
              </button>
              <Icon size={17} />
              <span>{label}</span>
              <Switch
                label={"Show " + label}
                on={prefs.visible.includes(id)}
                disabled={prefs.visible.length === 1 && prefs.visible[0] === id}
                change={(value) => setVisibility(id, value)}
              />
            </div>
          );
        })}
      </div>
    </>
  );
}
