// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import logo from "../../src-tauri/icons/32x32.png";

const settingsWindow = getCurrentWindow();

export function TitleBar() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let active = true;
    function syncMaximized() {
      settingsWindow
        .isMaximized()
        .then((value) => {
          if (active) setMaximized(value);
        })
        .catch(console.error);
    }
    syncMaximized();
    window.addEventListener("resize", syncMaximized);
    return () => {
      active = false;
      window.removeEventListener("resize", syncMaximized);
    };
  }, []);

  const sizeLabel = maximized ? "Restore" : "Maximize";
  return (
    <header className="window-titlebar">
      <div className="window-brand" data-tauri-drag-region="deep">
        <img src={logo} alt="" draggable={false} />
        <span>PowerFlyOut Settings</span>
      </div>
      <div className="caption-controls">
        <button
          aria-label="Minimize"
          title="Minimize"
          onClick={() => settingsWindow.minimize().catch(console.error)}
        >
          <Minus size={15} />
        </button>
        <button
          aria-label={sizeLabel}
          title={sizeLabel}
          onClick={() => settingsWindow.toggleMaximize().catch(console.error)}
        >
          {maximized ? <Copy size={13} /> : <Square size={13} />}
        </button>
        <button
          className="caption-close"
          aria-label="Close"
          title="Close"
          onClick={() => settingsWindow.close().catch(console.error)}
        >
          <X size={16} />
        </button>
      </div>
    </header>
  );
}
