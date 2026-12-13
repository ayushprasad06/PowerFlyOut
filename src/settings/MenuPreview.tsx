import { useState, type CSSProperties, type KeyboardEvent } from "react";
import { Monitor } from "lucide-react";
import { actions, type Action, type Preferences } from "./preferences";

export function MenuPreview({
  prefs,
  interactive = false,
}: {
  prefs: Preferences;
  interactive?: boolean;
}) {
  const items = prefs.order.filter((id) => prefs.visible.includes(id));
  const [selected, select] = useState<Action>(prefs.highlighted);
  const current = interactive && items.includes(selected) ? selected : prefs.highlighted;
  const vertical = prefs.position === "Left" || prefs.position === "Right";
  function navigate(event: KeyboardEvent<HTMLButtonElement>, id: Action) {
    const step = ["ArrowDown", "ArrowRight"].includes(event.key)
      ? 1
      : ["ArrowUp", "ArrowLeft"].includes(event.key)
        ? -1
        : 0;
    if (!step) return;
    event.preventDefault();
    const next = (items.indexOf(id) + step + items.length) % items.length;
    select(items[next]);
    event.currentTarget.parentElement?.querySelectorAll("button")[next]?.focus();
  }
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
      <div
        className={`preview-screen position-${prefs.position.toLowerCase()} ${vertical ? "tall" : ""}`}
      >
        <div className="wallpaper" aria-hidden="true">
          {[0, 1, 2, 3, 4, 5].map((i) => (
            <i key={i} style={{ "--i": i } as CSSProperties} />
          ))}
        </div>
        <div
          className={`mini-flyout ${vertical ? "vertical" : ""}`}
          style={{ "--opacity": (100 - prefs.transparency) / 100 + "%" } as CSSProperties}
        >
          {items.map((id) => {
            const { icon: Icon, label } = actions[id];
            const content = (
              <>
                <Icon size={19} />
                {prefs.labels && <small>{label}</small>}
              </>
            );
            const className = "mini-action" + (current === id ? " selected" : "");
            return interactive ? (
              <button
                key={id}
                className={className}
                title={label}
                aria-label={label}
                aria-pressed={current === id}
                autoFocus={id === prefs.highlighted}
                onKeyDown={(e) => navigate(e, id)}
                onFocus={() => select(id)}
                onClick={() => select(id)}
              >
                {content}
              </button>
            ) : (
              <span key={id} className={className} title={label} aria-label={label}>
                {content}
              </span>
            );
          })}
        </div>
      </div>
    </div>
  );
}
