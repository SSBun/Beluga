import React from "react";
import folder from "../assets/modern/folder-fill.svg";
import code from "../assets/modern/file-earmark-code-fill.svg";
import text from "../assets/modern/file-earmark-text-fill.svg";
import image from "../assets/modern/file-earmark-image-fill.svg";
import archive from "../assets/modern/file-earmark-zip-fill.svg";
import lock from "../assets/modern/file-earmark-lock-fill.svg";
import terminal from "../assets/modern/terminal-fill.svg";
import flag from "../assets/modern/flag-fill.svg";
import box from "../assets/modern/box-fill.svg";
import clock from "../assets/modern/clock-fill.svg";

export function modernIcon(name: string, type?: string) {
  switch (type) {
    case "folder":
      return { source: folder, color: "#79bafa" };
    case "subcommand":
      return { source: terminal, color: "#9bb6ce" };
    case "option":
      return { source: flag, color: "#b5a7d5" };
    case "history":
      return { source: clock, color: "#a2b5ca" };
    case "file": {
      const filename = name.split("/").pop()?.toLowerCase() ?? "";
      const extension = filename.split(".").pop() ?? "";
      if (
        /^\.env(?:\.|$)/.test(filename) ||
        ["pem", "key", "p12"].includes(extension)
      ) {
        return { source: lock, color: "#cf9ca6" };
      }
      if (
        [
          "png",
          "jpg",
          "jpeg",
          "gif",
          "svg",
          "webp",
          "avif",
          "heic",
          "ico",
        ].includes(extension)
      ) {
        return { source: image, color: "#9acb9d" };
      }
      if (["zip", "gz", "tar", "bz2", "xz", "7z", "rar"].includes(extension)) {
        return { source: archive, color: "#daac84" };
      }
      if (["json", "jsonc", "yaml", "yml", "toml", "xml"].includes(extension)) {
        return { source: code, color: "#e8c673" };
      }
      if (["css", "scss", "sass", "less"].includes(extension)) {
        return { source: code, color: "#bda2eb" };
      }
      if (
        [
          "ts",
          "tsx",
          "js",
          "jsx",
          "mjs",
          "cjs",
          "py",
          "rs",
          "go",
          "swift",
          "c",
          "h",
          "cpp",
          "java",
          "rb",
          "sh",
          "zsh",
          "html",
          "vue",
          "svelte",
        ].includes(extension)
      ) {
        return { source: code, color: "#83b9f4" };
      }
      return { source: text, color: "#a2b5ca" };
    }
    default:
      return { source: box, color: "#a2b5ca" };
  }
}

export default function ModernIcon({
  name,
  type,
  active = false,
  size = 16,
}: {
  name: string;
  type?: string;
  active?: boolean;
  size?: number;
}) {
  const icon = modernIcon(name, type);
  return (
    <span
      aria-hidden="true"
      className="modern-icon"
      style={{
        display: "inline-block",
        width: size,
        height: size,
        flexShrink: 0,
        backgroundColor: active ? "currentColor" : icon.color,
        maskImage: `url("${icon.source}")`,
        WebkitMaskImage: `url("${icon.source}")`,
        maskSize: "contain",
        WebkitMaskSize: "contain",
        maskRepeat: "no-repeat",
        WebkitMaskRepeat: "no-repeat",
        maskPosition: "center",
        WebkitMaskPosition: "center",
      }}
    />
  );
}
