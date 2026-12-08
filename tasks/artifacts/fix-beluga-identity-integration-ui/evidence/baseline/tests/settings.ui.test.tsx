import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "../src/App";
import { invoke } from "@tauri-apps/api/core";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn().mockResolvedValue(() => {}) }));
let root: Root;
let container: HTMLDivElement;
let status: { version: string; enabled: boolean; terminalAvailable: boolean; accessibility: boolean; candidateReady: boolean; sessions: { id: string; terminal: string; cwd: string; running: boolean }[]; terminals: { id: string; name: string; program: string; appInstalled: boolean; integrated: boolean }[] };
async function click(selector: string) { await act(async () => { (container.querySelector(selector) as HTMLElement).click(); }); }
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  status = { version: "0.1.0", enabled: true, terminalAvailable: true, accessibility: true, candidateReady: true, sessions: [], terminals: [
    { id: "terminal", name: "Terminal.app", program: "Apple_Terminal", appInstalled: true, integrated: false },
    { id: "iterm2", name: "iTerm2", program: "iTerm.app", appInstalled: false, integrated: false },
    { id: "ghostty", name: "Ghostty", program: "ghostty", appInstalled: true, integrated: false },
    { id: "rex", name: "Rex", program: "rex", appInstalled: true, integrated: false },
  ] };
  vi.mocked(invoke).mockReset().mockImplementation(async (command, args) => {
    if (command === "app_status") return structuredClone(status);
    if (command === "terminal_status") return structuredClone(status.terminals);
    if (command === "configure_terminal") {
      const input = args as { terminal: string; enabled: boolean };
      status.terminals.find((terminal) => terminal.id === input.terminal)!.integrated = input.enabled;
    }
    return undefined;
  });
  container = document.createElement("div"); document.body.append(container); root = createRoot(container);
  await act(async () => root.render(<App />));
});
afterEach(async () => { await act(async () => root.unmount()); container.remove(); vi.unstubAllGlobals(); });
it("侧栏切换到真实终端管理页，并区分未安装应用", async () => {
  await click('[data-page="terminals"]');
  expect(container.querySelector('[data-page="terminals"]')?.getAttribute("aria-current")).toBe("page");
  expect(container.querySelector("h1")?.textContent).toBe("终端集成");
  expect(container.querySelectorAll("[data-terminal]")).toHaveLength(4);
  expect((container.querySelector('[data-terminal="iterm2"] [data-action="configure-terminal"]') as HTMLButtonElement).disabled).toBe(true);
});
it("安装选中终端并以原生回读结果更新状态", async () => {
  await click('[data-page="terminals"]');
  await click('[data-terminal="ghostty"] [data-action="configure-terminal"]');
  expect(invoke).toHaveBeenCalledWith("configure_terminal", { terminal: "ghostty", enabled: true });
  expect(container.querySelector('[data-terminal="ghostty"]')?.textContent).toContain("已安装支持");
  expect(container.querySelector('[data-terminal="terminal"]')?.textContent).toContain("尚未安装支持");
});
it("安装失败时显示错误且不把终端标为已安装", async () => {
  vi.mocked(invoke).mockImplementation(async (command) => { if (command === "configure_terminal") throw new Error("配置区块不完整"); return structuredClone(command === "terminal_status" ? status.terminals : status); });
  await click('[data-page="terminals"]');
  await click('[data-terminal="ghostty"] [data-action="configure-terminal"]');
  expect(container.querySelector('[role="alert"]')?.textContent).toContain("配置区块不完整");
  expect(container.querySelector('[data-terminal="ghostty"]')?.textContent).toContain("尚未安装支持");
});
it("权限和关于分类保留可操作入口", async () => {
  await click('[data-page="permissions"]');
  expect(container.querySelector("h1")?.textContent).toBe("权限");
  await click('[data-action="permissions"]');
  expect(invoke).toHaveBeenCalledWith("open_accessibility_settings");
  await click('[data-page="about"]');
  expect(container.querySelector("h1")?.textContent).toBe("关于");
  expect(container.textContent).toContain("0.1.0");
});
it("现有连接不会被当作本次新建连接成功", async () => {
  status.sessions.push({ id: "existing", terminal: "Apple_Terminal", cwd: "/tmp", running: false });
  await act(async () => window.dispatchEvent(new Event("focus")));
  await click('[data-action="connect"]');
  expect(container.querySelector('[role="status"]')?.textContent).toContain("等待连接");
  status.sessions.push({ id: "other-terminal", terminal: "ghostty", cwd: "/tmp", running: false });
  await act(async () => window.dispatchEvent(new Event("focus")));
  expect(container.querySelector('[role="status"]')?.textContent).toContain("等待连接");
  status.sessions.push({ id: "new", terminal: "Apple_Terminal", cwd: "/tmp", running: false });
  await act(async () => window.dispatchEvent(new Event("focus")));
  expect(container.querySelector('[role="status"]')?.textContent).toContain("新终端已连接");
});
