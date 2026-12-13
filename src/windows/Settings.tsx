import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { getExtraResponsiveness, setExtraResponsiveness } from "../services/settings";

function Settings() {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    getExtraResponsiveness()
      .then(value => { if (active) setEnabled(value); })
      .catch(reason => { if (active) setError(String(reason)); });
    return () => { active = false; };
  }, []);

  async function changeResponsiveness(value: boolean) {
    setSaving(true);
    setError("");
    try {
      await setExtraResponsiveness(value);
      setEnabled(value);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSaving(false);
    }
  }

  function openFlyout() {
    invoke("open_flyout").catch(console.error);
  }

  return (
    <div className="flex h-screen flex-col items-center justify-center gap-6 bg-zinc-900 text-white">
      <h1 className="text-3xl font-semibold">
        PowerFlyOut
      </h1>

      <label className="flex items-center gap-2">
        <input
          type="checkbox"
          checked={enabled ?? false}
          disabled={enabled === null || saving}
          onChange={event => void changeResponsiveness(event.target.checked)}
          aria-describedby="responsiveness-description"
        />
        Extra Responsiveness
      </label>
      <p id="responsiveness-description" className="text-sm text-zinc-300">
        Keep the power menu ready for faster opening. Uses more memory while idle.
      </p>
      {error && <p role="alert">Could not update the setting. {error}</p>}

      <button
        onClick={openFlyout}
        className="cursor-pointer rounded-lg bg-blue-600 px-5 py-3 hover:bg-blue-500"
      >
        Preview Power Menu
      </button>
    </div>
  );
}

export default Settings;
