import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import { invoke } from "@tauri-apps/api/core";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn().mockResolvedValue(() => {}) }));
let root: Root;
let container: HTMLDivElement;
let status = { version: "0.1.0", enabled: true, terminalAvailable: true, accessibility: false, candidateReady: true, sessions: [] };
async function click(selector: string) { await act(async () => { (container.querySelector(selector) as HTMLElement).click(); }); }

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  status = { ...status, enabled: true, accessibility: false, sessions: [] };
  vi.mocked(invoke).mockReset().mockImplementation(async (command, args) => {
    if (command === "app_status") return { ...status };
    if (command === "set_completion_enabled") { status.enabled = (args as {enabled:boolean}).enabled; return status.enabled; }
    return undefined;
  });
  container = document.createElement("div"); document.body.append(container); root = createRoot(container);
  await act(async () => { root.render(<App />); });
});
afterEach(async () => { await act(async () => root.unmount()); container.remove(); vi.unstubAllGlobals(); });

describe("主窗口可操作入口", () => {
  it("提供权限设置按钮，不用命令标签代替入口", async () => {
    expect(container.querySelector("code")).toBeNull();
    await click('[data-action="permissions"]');
    expect(invoke).toHaveBeenCalledWith("open_accessibility_settings");
    expect(container.textContent).toContain("系统设置");
  });
  it("开关调用原生控制并显示真实返回状态", async () => {
    expect(container.querySelector('[role="switch"]')?.getAttribute("aria-checked")).toBe("true");
    expect(container.querySelector('[role="switch"]')?.classList.contains("is-on")).toBe(true);
    await click('[role="switch"]');
    expect(invoke).toHaveBeenCalledWith("set_completion_enabled", { enabled: false });
    expect(container.querySelector('[role="switch"]')?.getAttribute("aria-checked")).toBe("false");
    expect(container.querySelector('[role="switch"]')?.classList.contains("is-on")).toBe(false);
    expect(container.textContent).toContain("已暂停");
  });
  it("保存失败时不假装关闭成功，并给出错误", async () => {
    vi.mocked(invoke).mockImplementation(async (command) => { if (command === "set_completion_enabled") throw new Error("保存失败"); return { ...status }; });
    await click('[role="switch"]');
    expect(container.querySelector('[role="switch"]')?.getAttribute("aria-checked")).toBe("true");
    expect(container.querySelector('[role="alert"]')?.textContent).toContain("保存失败");
  });
  it("从系统设置返回时立即重读实际权限，不将旧状态留在标签上", async () => {
    expect(container.textContent).toContain("等待授权");
    status.accessibility = true;
    await act(async () => { window.dispatchEvent(new Event("focus")); });
    expect(container.textContent).toContain("已授权");
    expect(container.textContent).toContain("等待连接");
  });
  it("能够定位当前应用，方便重新添加正确版本", async () => {
    await click('[data-action="reveal-app"]');
    expect(invoke).toHaveBeenCalledWith("reveal_current_application");
  });
  it("连接终端通过原生操作打开会话", async () => {
    await click('[data-action="connect"]');
    expect(invoke).toHaveBeenCalledWith("connect_terminal");
    expect(container.textContent).toContain("等待连接");
  });
});
