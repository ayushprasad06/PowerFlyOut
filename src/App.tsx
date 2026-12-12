import { Power } from "lucide-react";
import "./App.css";

function App() {
  return (
    <div className="flex h-screen flex-col items-center justify-center gap-4 bg-zinc-900 text-white">
      <Power size={48} />

      <h1 className="text-3xl font-semibold">
        PowerFlyOut
      </h1>
    </div>
  );
}

export default App;