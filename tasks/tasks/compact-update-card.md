# 精简更新卡片并增加可选自动更新

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 00:22) |
| Artifacts | [Artifacts](../artifacts/compact-update-card/) |
| Kind | Task |

## Target
- [x] T1: 将更新面板改为适应状态的 Sparkle 2 风格紧凑卡片，支持十种语言。
- [x] T2: 保留手动和自动检查，增加可选择的自动下载和验签，用户决定何时重启安装。

## Result

- T1: 实际 macOS 窗口已是最新 400×157、发现新版本 400×229、下载 400×197、自动更新已就绪 400×166，错误详情按内容展开。十语 227 键及占位符一致。截图 /tmp/bgu.TkxVZN/latest.png、available.png、downloading.png、auto-ready.png。
- T2: 隔离 HOME、临时本机 HTTPS 源与独立签名密钥，缩短检查延时。0.3.0 后台下载，原生菜单及状态栏退出均安装 0.3.1，无重启，再次打开显示 0.3.1。旧检查偏好不自动授权。下载后关闭及验签失败保留 0.3.0。不可写失败提示和恢复后重试成功。见 /tmp/bgu.TkxVZN/negative.log 和 retrylog。未发布、未操作正式安装。
- Review gate: Skipped — [no-subagent] 当前会话提供 csl_review_config，无 csl_review_spawn 或其他独立只读审查执行工具。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 涉及退出时替换应用、签名验证、异步状态及用户授权。
- Snapshot: snapshot:tasks/artifacts/compact-update-card/evidence/f085ae94ee8e82afbfa70f46e02b0e87404e466da414348b872407e3fa345921.json#f085ae94ee8e82afbfa70f46e02b0e87404e466da414348b872407e3fa345921
- Evidence: 本机签名包双版本升级、失败与关闭开关验证，保留 Tauri 验签及手动安装。
- Task fingerprint: 87360da662e5e633ca74197ca644eb72431f30426de2c3bf07716f1f6944135f

## Verification

- Passed: pnpm check、cargo build --locked -p beluga --bins、Vite 构建、updater.rs 格式检查、git diff --check 通过，临时升级后 codesign --verify --deep --strict 通过。未运行测试套件，未使用正式发布包执行升级。
