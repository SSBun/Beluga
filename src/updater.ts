import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type UpdatePhase = "idle" | "checking" | "available" | "downloading" | "verifying" | "ready" | "installing" | "current" | "error" | "unconfigured";
export type UpdateSnapshot = {
  revision: number;
  phase: UpdatePhase;
  currentVersion: string;
  version: string | null;
  notes: string | null;
  downloaded: number;
  total: number | null;
  autoUpdate: boolean;
  error: string | null;
  retry: "check" | "download" | "install";
};

export function useUpdateStatus() {
  const [status, setStatus] = useState<UpdateSnapshot>();
  const [error, setError] = useState("");
  const revision = useRef(-1);
  useEffect(() => {
    let active = true;
    const accept = (next: UpdateSnapshot) => {
      if (active && next.revision >= revision.current) {
        revision.current = next.revision;
        setStatus(next);
      }
    };
    const read = () => {
      void invoke<UpdateSnapshot>("update_status").then((next) => {
        if (active) { accept(next); setError(""); }
      }).catch((cause) => { if (active) setError(String(cause)); });
    };
    const subscription = listen<UpdateSnapshot>("app-update-changed", ({ payload }) => accept(payload));
    void subscription.then(read).catch((cause) => { if (active) setError(String(cause)); });
    window.addEventListener("focus", read);
    return () => {
      active = false;
      window.removeEventListener("focus", read);
      void subscription.then((off) => off()).catch(() => {});
    };
  }, []);
  return { status, error };
}
