import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import appIcon from "./assets/app-icon.png";

type TerminalId = "terminal" | "iterm2" | "ghostty" | "rex";
type Page = "general" | "terminals" | "permissions" | "about";
type Terminal = { id: TerminalId; name: string; program: string; appInstalled: boolean; appPath?: string; integrated: boolean; error?: string };
type Status = {
  version: string; enabled: boolean; terminalAvailable: boolean; accessibility: boolean; candidateReady: boolean;
  sessions: { id: string; cwd: string; running: boolean; terminal?: string }[];
};
const pages: { id: Page; name: string; icon: string; color: string }[] = [
  { id: "general", name: "通用", icon: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8m-2-5h4l1 3 3 1 3-1 2 4-2 2v3l2 2-2 4-3-1-3 1-1 3h-4l-1-3-3-1-3 1-2-4 2-2v-3l-2-2 2-4 3 1 3-1z", color: "gray" },
  { id: "terminals", name: "终端集成", icon: "m5 7 5 5-5 5m8 0h6", color: "green" },
  { id: "permissions", name: "权限", icon: "M12 3 4 6v6c0 5 8 9 8 9s8-4 8-9V6zm-4 9 3 3 5-6", color: "blue" },
  { id: "about", name: "关于", icon: "M12 11v6m0-10v1m9 4a9 9 0 1 1-18 0 9 9 0 0 1 18 0", color: "purple" },
];
const programNames: Record<string, string> = { Apple_Terminal: "Terminal.app", "iTerm.app": "iTerm2", ghostty: "Ghostty", rex: "Rex" };
function Row({ title, description, children }: { title: string; description?: string; children?: React.ReactNode }) {
  return <div className="setting-row"><div className="setting-copy"><h3>{title}</h3>{description && <p>{description}</p>}</div><div className="row-actions">{children}</div></div>;
}
function Group({ title, children }: { title: string; children: React.ReactNode }) {
  return <section className="setting-section" aria-label={title}><h2>{title}</h2><div className="setting-group">{children}</div></section>;
}
export function App() {
  const [status, setStatus] = useState<Status>();
  const [terminals, setTerminals] = useState<Terminal[]>([]);
  const terminalRevision = useRef(0);
  const refreshTerminals = useCallback(async () => {
    const current = ++terminalRevision.current;
    const next = await invoke<Terminal[]>("terminal_status");
    if (current === terminalRevision.current) setTerminals(next);
  }, []);
  const [page, setPage] = useState<Page>("general");
  const [busy, setBusy] = useState<string | null>(null);
  const [connecting, setConnecting] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [noticePage, setNoticePage] = useState<Page>("general");
  const revision = useRef(0);
  const connectionBaseline = useRef(new Set<string>());
  const refresh = useCallback(async () => {
    const current = ++revision.current;
    const next = await invoke<Status>("app_status");
    if (current === revision.current) setStatus(next);
  }, []);
  useEffect(() => {
    let active = true;
    const update = () => { if (active) void refresh().catch((e) => { if (active) setError(String(e)); }); };
    const subscriptions = ["sessions-changed", "control-state-changed"].map((event) => listen(event, update));
    update(); window.addEventListener("focus", update);
    const visible = () => { if (!document.hidden) update(); };
    document.addEventListener("visibilitychange", visible);
    const timer = setInterval(update, 1500);
    return () => {
      active = false; window.removeEventListener("focus", update); document.removeEventListener("visibilitychange", visible); clearInterval(timer);
      for (const subscription of subscriptions) void subscription.then((off) => off()).catch(() => {});
    };
  }, [refresh]);
  useEffect(() => {
    if (page !== "terminals") return;
    let active = true;
    const update = () => { if (active) void refreshTerminals().catch((e) => { if (active) setError(String(e)); }); };
    const subscription = listen("control-state-changed", update);
    update();
    window.addEventListener("focus", update);
    const visible = () => { if (!document.hidden) update(); };
    document.addEventListener("visibilitychange", visible);
    return () => {
      active = false; ++terminalRevision.current;
      window.removeEventListener("focus", update);
      document.removeEventListener("visibilitychange", visible);
      void subscription.then((off) => off()).catch(() => {});
    };
  }, [page, refreshTerminals]);
  const newConnection = connecting ? status?.sessions.find((s) => !connectionBaseline.current.has(s.id) && s.terminal === "Apple_Terminal")?.id : undefined;
  useEffect(() => {
    if (!connecting) return;
    if (newConnection) { setConnecting(false); setNoticePage("general"); setNotice("新终端已连接，可在通用页开启自动补全。"); return; }
    const timer = setTimeout(() => { setConnecting(false); setNoticePage("general"); setNotice("等待连接超时，请检查新打开的 Terminal 窗口后重试。"); }, 15000);
    return () => clearTimeout(timer);
  }, [connecting, newConnection]);
  async function action(name: string, operation: () => Promise<unknown>, message?: string) {
    if (busy) return;
    setBusy(name); setError(""); setNotice(""); setNoticePage(page);
    try { await operation(); if (message) setNotice(message); await refresh(); }
    catch (e) { setError(String(e)); }
    finally { setBusy(null); }
  }
  const permissions = () => action("permissions", () => invoke("open_accessibility_settings"), "已打开系统设置和授权引导。请把浮窗中的应用图标拖入列表，再开启权限。");
  const reveal = () => action("reveal", () => invoke("reveal_current_application"), "已在 Finder 中定位当前应用。");
  const toggle = () => status && action("toggle", () => invoke("set_completion_enabled", { enabled: !status.enabled }));
  const connect = () => action("connect", async () => {
    connectionBaseline.current = new Set(status?.sessions.map((s) => s.id));
    await invoke("connect_terminal"); setConnecting(true);
  }, "已请求打开 Terminal，等待连接…");
  const configure = (terminal: Terminal) => action(`configure:${terminal.id}`, () => invoke("configure_terminal", { terminal: terminal.id, enabled: !terminal.integrated }).then(() => refreshTerminals()), terminal.integrated ? `${terminal.name} 的自动接入已移除，现有会话继续运行。` : `${terminal.name} 支持已安装。请新建窗口或标签页，新的 zsh 会话会自动接入。`);
  const open = (terminal: Terminal) => action(`open:${terminal.id}`, () => invoke("open_terminal", { terminal: terminal.id }), `已打开 ${terminal.name}。请新建窗口或标签页以加载已安装的支持。`);
  const connected = Boolean(status?.sessions.length);
  const phase = !status ? "正在读取状态" : status.enabled ? "已开启" : "已暂停";
  const permissionRow = <Row title="辅助功能权限" description={status?.accessibility ? "已授权，可用于将候选面板放在终端光标旁。" : "允许 Beluga 读取终端光标位置。返回应用后会自动检查授权状态。"}>
    <span className={`status-label ${status?.accessibility ? "positive" : ""}`}>{status?.accessibility ? "已授权" : "未授权"}</span>
    <button className="button" data-action="permissions" disabled={busy !== null} onClick={() => void permissions()}>{busy === "permissions" ? "正在打开…" : status?.accessibility ? "权限设置" : "设置权限"}</button>
  </Row>;
  return <div className="settings-shell">
    <aside className="sidebar">
      <div className="sidebar-titlebar" data-tauri-drag-region aria-hidden="true" />
      <div className="sidebar-brand" data-tauri-drag-region="deep"><img className="brand-mark" src={appIcon} alt="" draggable={false} /><div>Beluga<small>终端上下文补全</small></div></div>
      <nav aria-label="设置分类">{pages.map((item) => <button key={item.id} data-page={item.id} aria-current={page === item.id ? "page" : undefined} onClick={() => setPage(item.id)} className={`navigation-item ${page === item.id ? "selected" : ""}`}>
        <span className={`navigation-icon ${item.color}`}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={item.icon} /></svg></span>{item.name}
      </button>)}</nav>
      <div className="sidebar-status"><span className={`dot ${status?.enabled ? "ready" : ""}`} /><span>{phase}</span><small>{status?.version ? `版本 ${status.version}` : "正在连接应用"}</small></div>
    </aside>
    <main className="settings-main">
      <header className="page-header" data-tauri-drag-region="deep"><h1>{pages.find((item) => item.id === page)?.name}</h1></header>
      <div className="settings-content" id="settings-content">
        {page === "general" && <>
          <div className="application-summary"><img className="brand-mark large" src={appIcon} alt="" draggable={false} /><div><h2>Beluga</h2><p>在命令输入时获取上下文候选。</p></div><span className="phase">{phase}</span></div>
          <Group title="补全"><Row title="自动补全" description="关闭后隐藏候选面板并停止按键拦截。"><button className={`switch ${status?.enabled ? "is-on" : ""}`} role="switch" aria-label="自动补全" aria-checked={Boolean(status?.enabled)} disabled={!status || busy !== null} onClick={() => void toggle()}><span /></button></Row>
            <Row title="补全引擎"><span className="status-label"><span className={`dot ${status?.candidateReady ? "ready" : ""}`} />{status?.candidateReady ? "已就绪" : "正在加载"}</span></Row>
          </Group>
          <Group title="终端"><Row title="终端支持" description="为常用终端安装支持，新开的 zsh 会话会自动接入。"><button className="button" onClick={() => setPage("terminals")}>管理终端</button></Row>
            <Row title="当前连接" description={connected ? `已连接 ${status?.sessions.length} 个会话。候选跟随当前聚焦的终端。` : "也可以直接打开一个接入补全的 Terminal 窗口。"}><button className="button" data-action="connect" disabled={!status?.terminalAvailable || busy !== null || connecting} onClick={() => void connect()}>{connecting || busy === "connect" ? "正在连接…" : "连接终端"}</button></Row>
            {status?.sessions.map((session) => <Row key={session.id} title={programNames[session.terminal ?? ""] ?? "终端会话"} description={session.cwd}><span className="status-label">{session.running ? "命令执行中" : "等待输入"}</span></Row>)}
          </Group>
        </>}
        {page === "terminals" && <>
          <p className="page-description">为常用终端安装支持，新建窗口或标签页后自动接入。现有会话会继续运行。</p>
          <Group title="支持的终端">{terminals.map((terminal) => {
            const program = terminal.program;
            const count = status?.sessions.filter((s) => s.terminal === program).length ?? 0;
            return <div className="terminal-row" key={terminal.id} data-terminal={terminal.id}>
              {terminal.appPath ? <img className="terminal-icon" alt="" src={`fig://icon${terminal.appPath.split("/").map(encodeURIComponent).join("/")}`} /> : <span className="terminal-icon placeholder" aria-hidden="true">›_</span>}
              <div className="setting-copy"><h3>{terminal.name}</h3><p>{!terminal.appInstalled ? "未检测到终端应用" : terminal.integrated ? "已安装支持 · 新的 zsh 会话自动接入" : "已检测到应用 · 尚未安装支持"}</p>{count > 0 && <span className="connected-label">已连接 {count} 个会话</span>}{terminal.error && <p className="inline-error">{terminal.error}</p>}</div>
              <div className="row-actions"><button className="button" data-action="open-terminal" disabled={!terminal.appInstalled || busy !== null} onClick={() => void open(terminal)}>打开</button><button className={`button ${terminal.integrated ? "" : "accent"}`} data-action="configure-terminal" disabled={busy !== null || !terminal.appInstalled || !status?.terminalAvailable} onClick={() => void configure(terminal)}>{busy === `configure:${terminal.id}` ? "正在处理…" : terminal.integrated ? "移除支持" : "安装支持"}</button></div>
            </div>;
          })}{!terminals.length && <Row title="正在检测终端" description="读取本机终端和集成配置状态。" />}</Group>
          <p className="section-note">支持本地 zsh 会话。安装会添加 Beluga 管理的启动区块并备份原文件；移除支持会保留原有配置。Beluga 关闭时，新的终端会话仍按原配置启动。</p>
          <button className="text-button" disabled={busy !== null} onClick={() => void action("refresh-terminals", refreshTerminals)}>重新检测</button>
        </>}
        {page === "permissions" && <><p className="page-description">权限由 macOS 管理。Beluga 会在返回应用时检查实际授权状态。</p><Group title="系统权限">{permissionRow}<Row title="检查权限" description="重新读取 macOS 当前的实际授权状态。"><button className="button" disabled={busy !== null} onClick={() => void action("check-permissions", refresh, "已重新检查权限状态。")}>{busy === "check-permissions" ? "正在检查…" : "重新检测权限"}</button></Row></Group><Group title="授权恢复"><Row title="显示当前应用" description="如果系统开关已开启，但应用仍未获授权，请移除旧条目，再添加当前版本。"><button className="button" data-action="reveal-app" disabled={busy !== null} onClick={() => void reveal()}>在 Finder 中显示</button></Row></Group><p className="section-note">本地开发版本重新构建后，macOS 可能要求重新授权。</p></>}
        {page === "about" && <><div className="about-heading"><img className="brand-mark large" src={appIcon} alt="" draggable={false} /><h2>Beluga</h2><p>终端上下文补全</p><span className="status-label">版本 {status?.version ?? "—"}</span></div><Group title="应用信息"><Row title="应用位置"><button className="button" onClick={() => void reveal()}>在 Finder 中显示</button></Row><Row title="开源许可" description="基于旧版 Fig / Amazon Q CLI 的补全核心，保留上游 MIT 与 Apache-2.0 许可证。" /></Group></>}
        {notice && noticePage === page && <p className="feedback" role="status">{notice}</p>}
        {error && <p className="feedback error" role="alert">{error}</p>}
      </div>
    </main>
  </div>;
}
