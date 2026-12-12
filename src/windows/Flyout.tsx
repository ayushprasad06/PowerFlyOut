import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Power, Moon, Lock, Battery } from "lucide-react";

function Flyout() {
  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        getCurrentWindow().close().catch(console.error);
      }
    }

    window.addEventListener("keydown", handleKeyDown);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, []);

  return (
    <div className="flex h-screen items-center justify-evenly bg-zinc-900 text-white">
      <Lock size={32} />
      <Moon size={32} />
      <Battery size={32} />
      <Power size={32} />
    </div>
  );
}

export default Flyout;