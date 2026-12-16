import { useEffect, useState } from "react";
import { useLanguage } from "../../../../src/i18n";
import { listenForRemoteSpecs, remoteItem } from "../remoteEnvironment";
import Suggestion from "./Suggestion";

export function useRemoteFrame() {
  const [frame, setFrame] = useState<string | null>(null);
  useEffect(() => {
    const update = (e: Event) => setFrame((e as CustomEvent<string | null>).detail);
    const listener = listenForRemoteSpecs();
    window.addEventListener("beluga:ssh-panel", update);
    return () => {
      void listener.then(stop => stop());
      window.removeEventListener("beluga:ssh-panel", update);
    };
  }, []);
  return frame;
}

// ZLE owns selection and insertion. Never resolve icons against a local path.
export function RemotePanel({ frame, modern }: { frame: string; modern: boolean }) {
  const { t } = useLanguage();
  const [selected, kind, ...items] = frame.split("|");
  const active = items[Number(selected) - 1];
  const hint = remoteItem(kind, active)?.description ?? (kind === "path"
    ? t(active.endsWith("/") ? "folder" : "file") : active);
  return (
    <div className={`p-1 ${modern ? "autocomplete-modern" : ""}`} style={{ pointerEvents: "none", width: "100vw", color: "rgb(var(--main-text-color))" }}>
      <div className="bg-main-bg overflow-hidden rounded shadow-[0px_0px_3px_0px_rgb(85,_85,_85)]">
        {items.map((name, index) => {
          const item = remoteItem(kind, name);
          const type = kind === "path" ? (name.endsWith("/") ? "folder" : "file")
            : item?.type ?? (name.startsWith("-") ? "option" : "subcommand");
          const description = type === "folder" || type === "file" ? t(type) : item?.description ?? "SSH";
          const icon = type === "subcommand" ? "command" : type === "arg" ? "box" : type;
          return <Suggestion key={index} modern={modern} style={{ height: 28 }}
            suggestion={{ name, type, description, icon: `fig://icon?type=${icon}` }}
            onClick={() => {}} isActive={index + 1 === Number(selected)} commonPrefix=""
            iconPath="" searchTerm="" iconSize={18} fuzzySearchEnabled={false} />;
        })}
        <div className="truncate px-2 text-xs" style={{ height: 24, lineHeight: "24px" }}>{hint}</div>
        <div className="flex items-center justify-between px-2 text-xs opacity-70" style={{ height: 26 }}>
          <span>SSH</span><span>⌃P ↑　⌃N ↓　Tab ↹　⌃G ×</span>
        </div>
      </div>
    </div>
  );
}
