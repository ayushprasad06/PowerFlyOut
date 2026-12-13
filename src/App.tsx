import { lazy, Suspense } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import Flyout from "./windows/Flyout";
import "./App.css";

const Settings = lazy(() => import("./windows/Settings"));

function App() {
  const isFlyout = getCurrentWindow().label === "flyout";
  if (isFlyout) return <Flyout />;
  return (
    <Suspense fallback={null}>
      <Settings />
    </Suspense>
  );
}

export default App;
