import { getCurrentWindow } from "@tauri-apps/api/window";
import Settings from "./windows/Settings";
import Flyout from "./windows/Flyout";
import "./App.css";

function App() {
  const windowLabel = getCurrentWindow().label;

  return windowLabel === "flyout" ? <Flyout /> : <Settings />;
}

export default App;