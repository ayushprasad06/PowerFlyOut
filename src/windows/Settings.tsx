import { invoke } from "@tauri-apps/api/core";

function Settings() {
  function openFlyout() {
    invoke("open_flyout").catch(console.error);
  }

  return (
    <div className="flex h-screen flex-col items-center justify-center gap-6 bg-zinc-900 text-white">
      <h1 className="text-3xl font-semibold">
        PowerFlyOut
      </h1>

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