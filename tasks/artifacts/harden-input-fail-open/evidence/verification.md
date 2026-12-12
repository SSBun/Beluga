# 输入安全加固验证记录

本轮仅验证工作区源码、隔离管道/PTY/Unix socket与受控子进程。没有启动真实桌面输入拦截，没有撤销或重新授予系统权限，没有重写用户当前的终端启动脚本，没有替换或启动已有应用包。

| 检查 | 实际结果 | 证据 |
| --- | --- | --- |
| Rust输入安全、输入路由、补全开关回归 | 19 + 7 + 3项通过；同时完成当前原生库和辅助程序编译 | [Rust日志](rust-tests.log) |
| 候选页面续期 | 5项通过：在途请求不堆积、跨effect/新会话共享上限、卸载停止、故障重试/日志节流、日志异常不阻断清理 | [续期日志](heartbeat-tests.log) |
| 前端构建 | 通过，包含工作区已有Classic/Modern改动 | [构建日志](frontend-build.log) |
| 主工程与autocomplete TypeScript检查 | `pnpm run check`和`pnpm exec tsc --noEmit -p packages/autocomplete/tsconfig.json`通过 | [类型检查日志](typecheck.log) |
| 开发/应用包helper入口 | 开发启动先编译helper，bundle映射对应Resources/bin；两条路径另有Rust临时目录回归测试 | [入口配置检查](entry-check.log) |
| 被测试的helper字节身份 | 保存Cargo构建产物SHA256；主应用和已安装版本不据此被认定已更新 | [产物信息](checked-helper.json) |
| 补丁空白检查 | `git diff --check`通过 | 本次执行记录 |

复现命令：

```sh
cargo test -p beluga --test input_safety --test input --test controls
pnpm exec vitest run --project bridge tests/completion-heartbeat.test.ts
pnpm run build
pnpm run check
pnpm exec tsc --noEmit -p packages/autocomplete/tsconfig.json
git diff --check
```

## 已建立的链路证据

T1：开发或bundle路径解析到对应helper；stdin经InputRouter后由有界单写队列送入子PTY。IPC生产者不等待宿主写入；发送有80ms预算，单帧最多1MiB。宿主每轮根据设置、AX可信/焦点结果及候选页活性生成有效租约；helper独立按400ms租约过期停止拦截。候选页每200ms续期，宿主认可的前端活性期限为1.5s。配置丢失/过期、背压、断连及超限通过隔离测试验证；这不证明任意系统调度条件下精确的端到端恢复时间。

T2：守护程序就绪发生在集成shell启动和raw接管之前；生命线保持到helper进程结束，使恢复序列晚于该进程的所有输出线程。守护在恢复termios后有界发送终端鼠标/焦点/粘贴复位序列。正常关闭、生命线拥有者正常退出及SIGKILL场景均在新建PTY验证。Darwin恢复canonical模式会由内核设置暂态PENDIN，测试通过独立内核往返案例确认并只在比较中排除此位。原生菜单和授权拖拽已编译；拖拽源由主线程槽显式持有至结束回调，启动失败的nil返回显式转为错误；真实窗口退焦、关闭、拖拽取消/结束与补全选择插入未在桌面上验收，T2仍不勾选。

T3：34项针对性测试通过，未执行整个项目测试套件。测试PTY/连接不绑定用户真实键盘。非TTY回退使用管道及临时ZDOTDIR，不连接真实输入设备；保持BELUGA_ACTIVE递归保护。源码与日志由任务的managed snapshot固定，不以Git HEAD替代脏工作区字节身份。

## 原生API与所有权依据

当前Cargo宿主的`xcrun vtool -show-build target/debug/Beluga`显示最低系统11.0、SDK26.2。新增原生拖拽API自macOS10.7可用。Tauri的WebView不能直接提供NSPanel响应链或NSDraggingSession所需真实NSEvent，因此使用局部AppKit桥接，原生对象留在桥接内部，界面只接收完成结果。

[Apple beginDraggingSession文档](https://developer.apple.com/documentation/appkit/nsview/begindraggingsession(with:event:source:))说明无法启动时可能返回nil，且结束或取消后向源发送结束回调。实现对nil显式处理，并独立持有源对象至该回调，不把临时ProtocolObject参数当作完整会话的所有权保证。SDK头文件与objc2生成声明的非空返回不替代该失败路径处理。这是源码/API核对，不是运行验证。

## 尚未建立的结论

- 没有定位或复现用户报告的整个Mac键盘/鼠标失效根因；终端恢复测试不能证明WindowServer或系统全局输入故障已消除。
- 权限失效测试覆盖可信/焦点策略输入及租约到期，未实际撤销macOS TCC权限。
- 原生状态菜单改为普通激活面板并显式退焦；授权拖拽仅使用本窗口的近期真实鼠标事件，移除合成事件依赖。两者仍需要受控macOS环境的实际验证；编译不证明焦点和拖拽正确。
- 授权拖拽30s应答超时不会取消操作系统的实际拖拽会话；在真正的结束回调前保留会话占用，防止叠加启动。其关闭/取消/应用退出边界尚未实测。
- 守护启动曾在1s握手截止发生一次测试波动；单独复查约6ms就绪，未确认底层原因。当前3s启动预算在raw接管之前，失败回退普通shell；恢复测试截止和运行期I/O预算未因此放宽。
- 出错时不自动重放已经交给宿主的动作，避免重复Enter/提交；PTY队列满时整块拒绝插入并撤销连接，不会部分插入后拼接原始按键。该故障下界面选择结果可能未写入，不构成消息级插入成功确认。
- 用户已有应用、启动脚本和旧终端进程未更新；这些证据仅适用于当前源码构建的新helper及对应宿主。
- 当前会话无fresh、只读隔离Reviewer派发工具，未开展独立R2审查。配置解析工具不等于审查能力，主Agent自查不替代独立审查。
