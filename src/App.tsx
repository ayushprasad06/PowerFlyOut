import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import Settings from "./windows/Settings";
import Flyout from "./windows/Flyout";
import "./App.css";

function App() {
  const isFlyout = getCurrentWindow().label === "flyout";

  useEffect(() => {
    if (isFlyout) return;

    async function showWindow() {
      const currentWindow = getCurrentWindow();
      await currentWindow.show();
      await currentWindow.setFocus();
    }

    showWindow().catch(console.error);
  }, [isFlyout]);

  return isFlyout
    ? <Flyout />
    : <Settings />;
}

export default App;
