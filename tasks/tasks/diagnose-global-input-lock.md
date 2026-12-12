# 定位全局键盘与鼠标输入失效风险

| Field | Value |
| --- | --- |
| Status | In Progress (2026-12-12 13:25) |
| Kind | Task |

## Scope

安全只读调查用户报告的整个 macOS 键盘与鼠标点击失效。不得主动启动应用、生成全局键鼠事件、撤销系统权限或在主桌面复现输入失效。终端卡顿与系统级事件投递故障分开解释。

## Plan

1. 已核查终端辅助程序、IPC、权限守卫、候选窗口、原生菜单、授权拖拽及退出清理链路。
2. 获取一次具体故障的大致时间和故障前的最后操作，用于关联系统焦点、TCC与窗口服务记录。
3. 先设计不连接用户真实输入的隔离PTY/socket故障注入；若进入修复，单独对齐实现目标并检查全新只读独立审查能力。输入/权限边界修改应按R2处理，不以主Agent自查替代独立审查。

## Decisions

当前仅诊断，不将未复现的系统级故障归因为普通终端raw模式。当前进程快照未发现存活的Beluga或beluga-term；未启动任何新实例，未执行单元测试或项目测试套件。

## Execution Log

### 001 — 键盘路径与恢复风险

已读入口为 src-tauri/src/bin/beluga-term.rs：辅助程序启用终端raw模式，在stdin线程解析PTY输入，将匹配键及焦点通知同步send到Unix socket；send持有Mutex并调用无超时writeln，正常Forward也会等待PTY writer锁。broker端Session::send同样为无超时的锁内socket写入。IPC背压或阻塞可能停住终端输入线程；这是静态可达风险，尚未执行故障注入。helper收到socket EOF后清空properties，但没有心跳/拦截租约，以保证连接尚在而宿主无响应时自动放行。

RawMode Drop仅关闭focus reporting并调用disable_raw_mode，辅助程序主要等待child.wait；强制终止不保证执行Drop。正常主应用退出只显式关闭状态菜单并删除socket路径，未逐会话发送释放拦截；进程退出后socket关闭可能让helper清空拦截，不能据缺少显式发送就认定主应用每次退出必卡。上述机制能解释终端输入阻塞或终端状态残留，不能独立解释其他macOS应用的键盘与鼠标点击都失效。

### 002 — 原生焦点、拖拽与权限链路

已读的项目键盘路由为PTY字节处理；当前所查源码范围未发现CGEventTap注册实现，不将有限搜索作为全局不存在的证明。原生status_menu/macos.rs使用可成为key的Nonactivating NSPanel和makeKeyAndOrderFront；resignKeyWindow调用super并orderOut，正常shutdown同样orderOut和移除statusItem。该机制涉及跨应用键盘焦点，但尚无事故时的窗口/焦点记录证明泄漏。permission_guide通过drag 2.1.1调用AppKit beginDraggingSession；现有状态没有提供故障时是否正在拖拽的信息。

platform::caret_for在读取AX信息前检查trusted；80ms后台循环调用session_caret，并依面板可见性变化发送拦截状态。权限撤销与阻塞IO的交互需要隔离验证，不能直接认定已定位。查询最近30分钟的局部系统日志只能看到当时正常事件投递片段，无法对应用户事故；进一步2小时聚合查询20秒超时，不把查询失败作为没有系统异常的证据。后续应以具体故障时间作窄范围查询，避免重负载扫描。

### 003 — 当前边界与待补信息

已确认输入路径存在缺少有界写入、宿主失联租约和非正常退出清理的静态风险。尚未取得整个macOS键鼠失效的可定位事故或隔离复现，不能宣称根因已确定或故障已修复。需要用户提供最近一次故障大致时间及最后操作，优先区分菜单面板、授权操作、拖拽和普通补全过程。未修改产品、用户Shell配置或系统权限。

## Target

- [ ] T1: 安全地核查全局事件拦截、权限丢失和退出清理链路，交付有证据及不确定性边界的故障定位和修复范围，不主动制造系统输入失效。
