# F05.1 交互式历史搜索

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 00:45) |
| Artifacts | [Artifacts](../artifacts/interactive-history-search/) |
| Kind | Task |

## Plan

1. 在历史服务中复用可读权限、排除规则及保留期限，按记录查询和删除。
2. 新终端会话绑定可配置的 ZLE 快捷键，在终端备用屏幕显示交互面板，退出后由原会话更新编辑行。
3. 隔离验证终端交互、编译与设置文案，保留并行修改。

## Execution Log

现有补全面板可拦截 Ctrl+R。配置的搜索键须优先交给 ZLE，搜索期间暂停补全按键拦截，退出后恢复。

首次真实 PTY 验证发现默认输入后端无法初始化，改用 crossterm 的 use-dev-tty 后在真实 zsh、beluga-term 和本地应用服务间验证成功。确认代理会暂停补全拦截，过滤延迟到达的写入。搜索选择和删除重新核验记录与策略。新会话快捷键可选 Ctrl+R、Ctrl+G、Ctrl+O 或关闭。

## Task Summary

在终端备用屏幕中提供模糊历史搜索、匹配高亮、记录元数据、插入、复制和确认删除。设置及搜索使用十种语言。没有改动用户的历史数据库、系统剪贴板或安装版本。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用 ZLE、历史策略和本地通信 | 快捷键在新会话生效 |
| Stability | B | 隔离 PTY 核对选取、恢复光标和单条删除 | 未验证所有终端及插件组合 |
| Completeness | B | 实际应用与临时库联动，前端设置切换及编译检查通过 | 复制仅静态核对，未执行系统剪贴板写入 |

## Target

- [x] T1: 用可配置的 Ctrl+R 打开独立面板，实时模糊搜索本地历史并高亮，展示命令、目录、执行时间与退出状态，支持上下选择、回车仅插入、Esc 取消、复制和删除，遵守历史隐私与会话隔离。

## Result

- T1: 临时 HOME 和 SQLite 中以 gt 匹配 git，中文茶字有高亮。按 Esc 恢复 draft 和位置 4，回车后编辑行是 git status、位置 10，没有执行。重复记录确认删除后由两条变一条。排除项、敏感命令、过期及 127 均未显示。关闭智能历史后面板不显示命令，关闭按键后 Ctrl+R 回到 zsh 原生搜索。Ctrl+Y 重新取回受策略保护的记录后通过标准输入传给 pbcopy。模拟 IPC 的 760×540 设置页在德语与简体中文间切换，控件间隔 15 像素，设置可选 Ctrl+G。pnpm check、Vite 生产构建、Rust 离线构建、zsh 语法和 git diff --check 通过。未运行测试套件或独立审查。
- Review gate: Skipped — [no-subagent] 当前宿主没有独立只读子代理调度工具，未执行独立审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 涉及终端按键路由、历史隐私与单行删除。
- Snapshot: snapshot:tasks/artifacts/interactive-history-search/evidence/2a004ce8f5f72ad3d5ca9f7c63ce45178cbc7a48cd13e7ce3c05d56fde0138e0.json#2a004ce8f5f72ad3d5ca9f7c63ce45178cbc7a48cd13e7ce3c05d56fde0138e0
- Evidence: T1 的隔离真实 PTY、临时 SQLite 及设置页验证，21 个文件快照。
- Task fingerprint: b2e272d868d4c835de78b746846b3d05a18b63d515df4881d53fa66912310f68

## Verification

- Passed: Rust 和 Vite 构建、十语类型检查、zsh 语法、差异检查以及真实代理插入、取消、中文搜索和单条删除通过。系统剪贴板仅检查代码路径。
