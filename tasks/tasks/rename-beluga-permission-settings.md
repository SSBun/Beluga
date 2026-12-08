# 更名 Beluga 并集中权限设置

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 13:58) |
| Artifacts | [Artifacts](../artifacts/rename-beluga-permission-settings/) |
| Kind | Task |

## Target
- [x] T1: 应用对外名称统一为 Beluga，应用包、窗口、设置页和用户可见提示使用新名称，保留鲸尾图标。
- [x] T2: 权限状态、权限检测与权限操作控件集中在权限页，通用页、终端集成页及侧栏不再重复显示权限状态或操作。
- [x] T3: 保留已有设置、历史与终端支持兼容性，完成构建、签名及实际界面验证，不代替用户授予系统权限。

## Scope

工作区为 `/Users/caishilin/Desktop/Fig-Verge`。用户明确要求应用更名为 Beluga，并将全部权限检测相关控件集中到「权限」页。保留鲸尾图标、既有数据及终端集成兼容性。是否更改内部协议标记、数据目录或应用标识，应先调查兼容影响，不能机械全局替换。项目目录暂不移动。

## Plan

1. 用户已确认完整 T1–T3，本次继续沿用原记录与原工作区。
2. 已完成对外名称与权限展示修改，内部标识及数据路径保留；构建最终版本并验证一次性终端启动脚本路径更新。
3. 使用本机 cua-driver 核对实际应用包各设置页、权限重新检测、应用定位和独立授权引导；比较设置、历史与 Shell 配置指纹。
4. 完成结果记录、自评及 R2 独立只读审查，修复发现后进行最终验证。

## Decisions

用户已选择 Beluga 作为应用新名称，替代此前仅推荐而未选定的状态。用户截图圈出「终端集成」页底部的辅助功能权限区域，箭头指向「权限」页。参考截图已按原字节保存到 [权限控件迁移参考](../artifacts/rename-beluga-permission-settings/reference/权限控件迁移参考.png)。

用户在本次会话完整目标展示后回复「yes」，已确认 T1–T3 及边界。保留旧 bundle 标识、数据目录、终端二进制名和 Shell 管理标记，以兼容既有设置、历史及安装区块；仅修改对外品牌与展示位置。

## Execution Log

### 001 — 记录需求与暂停交接

已读取用户截图并创建本任务；尚未读取本次实现源码，未修改应用名称、权限界面、构建配置或用户数据。用户要求在 Fig-Verge 工作区保存 Paused 任务后切换新会话，沿用原记录，不新建重复任务。

应用代码基线为 `dd1d99c feat: integrate whale branding and macOS icon assets`；暂停前 Git 工作区仅有本任务索引和新记录，随后新增本任务参考截图。先前更名建议及图标任务已完成；权限引导原生拖动、终端实际候选交互等其他任务仍保留原有 Blocked/R2 义务，不因本次暂停而改变。

会话聚焦工具仍绑定 MyWiki，不能识别本工作区任务。任务生命周期使用显式 `--workspace /Users/caishilin/Desktop/Fig-Verge` CLI 保存，新会话应直接打开 Fig-Verge 工作区。

### 002 — 恢复与兼容方案

本会话用户确认完整目标，已恢复并聚焦原任务。Git 基线仍为 dd1d99c，未发现产品代码的既有未提交修改。设置界面由 src/App.tsx 渲染，权限状态来自 app_status，打开系统设置沿用原命令及独立引导窗口。旧数据目录、broker socket、FIG_VERGE 环境变量、Shell 管理标记及 helper 名互相依赖，全部保留；对外产品名、标题、提示与签名脚本默认产物路径改为 Beluga。权限展示仅保留权限页与独立授权引导，通用页和侧栏只显示补全启用状态，终端页保留终端检测。agent-desktop 不在 PATH，将检查 cua-driver 是否可用于实际界面验证；不改系统权限。

### 003 — 展示修改与启动脚本兼容

已将配置产品名、窗口标题、HTML 标题、主界面、授权引导及用户提示改为 Beluga，签名脚本默认路径指向 Beluga.app；README 只更新受本次更名影响的事实。权限状态和授权操作仅在权限页展示，新增手动重新检测权限入口，保留独立系统授权引导。侧栏与通用页状态仅对应自动补全开关。

自查发现 installed 会将启动脚本与按当前 helper 路径生成的内容逐字比较，更名会改变包路径。新增启动阶段一次性更新：仅在 Beluga.app、旧版生成脚本逐字一致、原管理区块存在且脚本不是符号链接时，原子替换生成脚本中的包路径；保留旧生成注释以兼容逐字比较，不修改 .zshenv、集成配置、设置和历史。用户编辑过的脚本不覆盖。因涉及持久化启动脚本兼容，按 R2 准备独立审查。已确认只读 reviewer carrier 可访问本仓库，工具仅 read/grep/find/ls，不创建 worktree。

pnpm check 已通过；首轮 pnpm build:app 与本地签名通过。因新增兼容处理，正在重新构建最终版本，不能用首轮产物证明后续代码。cua-driver 已有辅助功能与录屏权限，后续仅操作目标应用；未运行单元测试。

### 004 — 最终包与实际界面自查

完整构建与本地签名成功。实际页面检查发现全局反馈会把权限操作消息带到关于页，已将操作反馈绑定发起页面，重新构建、签名并实际验证切页后不再显示授权消息。最终应用 PID 91718，主窗口 85234，候选标题 Beluga 候选，引导窗口 85281，品牌与鲸尾图标核验通过。pnpm check、严格签名和 helper probe、zsh 语法检查均通过；未运行测试套件。

首次更名启动前后设置、历史、集成配置与 .zshenv 指纹一致，生成启动脚本精确匹配仅替换旧包路径的预期；第二次启动脚本保持更新结果，三终端均识别已安装。最终运行期间历史文件哈希出现变化，未保存原库副本，故不声称最终历史字节不变；原路径库可读取 25 条记录且 quick_check 为 ok。历史写入逻辑未改。实际权限仍未授权，没有授予系统权限；原生拖动及三终端完整候选交互保持其他任务的原状态。本任务证据见验证记录及同目录 JSON/PNG。

## Task Summary

**设置界面与品牌**：[src](../../src/) 的设置界面和独立授权引导使用 Beluga。权限展示与操作集中到权限页，新增手动重新检测，移除其他页的重复区域；操作反馈仅在发起页面展示，鲸尾素材保留。

**应用包及终端兼容**：[src-tauri](../../src-tauri/) 更改产品名、窗口标题与用户提示，保留 bundle 标识、数据目录、helper 名、协议和管理标记。启动时仅对逐字匹配的旧版生成脚本更新包路径，保留用户 Shell 配置及编辑内容。

**构建入口与说明**：[scripts](../../scripts/) 的签名入口默认定位 Beluga.app；[index.html](../../index.html)、[autocomplete.html](../../autocomplete.html) 和 [README.md](../../README.md) 同步新名称与权限入口相关说明。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 沿用现有设置组件、状态接口和签名流程；只增加页面反馈归属及旧生成脚本的精确路径更新，无新依赖或数据迁移。 | 旧内部命名为兼容而保留，不能据此宣称内部标识全量更名。 |
| Stability | A | 类型检查、完整构建、严格签名、helper probe、脚本语法与实际页面核验通过；首次启动数据指纹和预期脚本哈希匹配。 | 用户编辑脚本和符号链接拒绝路径仅静态检查；未运行测试套件，实际权限未授予，其他候选交互任务未验收。 |
| Completeness | S | T1–T3 的品牌、权限集中、兼容及构建签名实际界面证据已归档。 | 历史库首次启动字节保留，后续运行期间变化未逐条比较；最终库完整性正常，不将本次结果扩大为其他 Blocked 任务完成。 |

## Resume Context

- Schema: task-resume-context/v1
- Saved at: 2026-12-08 12:55
- Progress: "已创建同一工作区任务并读取用户参考截图，已展示完整 Target；用户要求暂停交接。尚未调查实现源码、尚未修改应用或配置。已归档截图并保存 Scope、Plan、Decisions 和 Execution Log。"
- Partial results: "当前记录 tasks/tasks/rename-beluga-permission-settings.md；索引 tasks/tasks.md；参考图片 tasks/artifacts/rename-beluga-permission-settings/reference/权限控件迁移参考.png。没有产品实现结果。"
- Verification: "已核对暂停前 Git 状态只含本任务索引与记录，随后复制参考图。未执行构建、类型检查、单元测试、签名或界面验证，因为没有开始实现。Paused 状态及八项恢复字段将在保存后回读。"
- Remaining work: "完成 Beluga 对外更名，调查旧名称依赖与兼容性，将所有权限状态/检测/操作集中到权限页，验证功能与打包并按实际风险完成审查。尚无本任务的代码审查或通过结论。其他 Blocked/R2 任务不得混为已完成。"
- Decisions: "用户明确选名 Beluga 并要求全部权限检查控件进入权限页。保留鲸尾图标、既有数据及终端支持兼容，不代授系统权限。完整 Target 仅展示，用户未明确确认；暂停请求不等于接受目标，续作按当前指令和原记录处理对齐。"
- Next action: "在新会话直接打开 /Users/caishilin/Desktop/Fig-Verge，读取本任务和归档图片，核对 Git 现状及用户当前指令，再按 task-execute 恢复原记录并处理待核对目标；此后调查名称与权限界面依赖，不另建重复任务。"
- Dependencies: "仓库基线 dd1d99c，分支 main；本任务只新增任务记录/参考截图并修改任务索引，未改产品代码。项目沿用 Rust、TypeScript、React、Tauri；本机有 Xcode/ImageMagick/签名及 GUI 工具，恢复时需重新核对可用性。系统授权由用户本人完成。当前会话聚焦工具绑定 MyWiki 失败，生命周期使用显式 Fig-Verge workspace CLI。"
- Transfer requirements: "同机新会话可直接读取任务、索引与截图；暂停记录及截图尚未 Git 提交或推送。跨机需携带这些未提交文件和 dd1d99c 代码及项目依赖，不代表已经同步。截图已从原临时位置按字节归档，无需依赖临时目录；没有凭据需要转移。"

## Result

- T1: 最终包 CFBundleName/DisplayName 均为 Beluga；实际主窗口、候选标题、菜单、关于页和授权引导均使用新名，鲸尾图标字节与素材一致。详见 evidence/最终应用包核验.json、各页 PNG/JSON 和验证记录.md。
- T2: 最终应用实际点击四个设置页：通用与终端页无重复权限区域，侧栏只显示补全开关；权限页重新检测与打开授权引导成功，切至关于页不带入权限反馈。详见 evidence/权限页.json、关于页.json、终端集成页.json。
- T3: 完整构建、类型检查和最终包严格签名通过；首次重启设置/历史/集成配置/.zshenv 哈希一致，启动脚本仅更新包路径且三终端仍识别已安装，helper probe 与 zsh -n 均为0。后续历史库变化未逐条比较但 quick_check=ok；未授予系统权限、未运行测试或声称其他任务完成。详见 evidence/验证记录.md。
- Review gate: Passed — 独立只读审查 round-01 无缺陷；主会话 check-evidence 已验证44文件快照与报告字节，关闭审查所列身份核验条件。补读 src/main.tsx 无相对基线改动。保留报告中非阻断验证限制。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 更名涉及已安装终端生成脚本路径的持久化兼容更新，需要独立审查拒绝条件和数据边界。
- Snapshot: snapshot:tasks/artifacts/rename-beluga-permission-settings/evidence/b08d2f9d60a0707e0efa2deb9ae20bb3f1aa6585205b4dee89d326b8d01b2c49.json#b08d2f9d60a0707e0efa2deb9ae20bb3f1aa6585205b4dee89d326b8d01b2c49
- Evidence: tasks/artifacts/rename-beluga-permission-settings/evidence/验证记录.md；最终应用包核验.json、最终数据核验.json 和实际页面 JSON/PNG。
- Task fingerprint: 6ce844b4480b5e5a545ad86f311d9c9359a84400e508f28cae692e2ba4465b74

## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/rename-beluga-permission-settings/reviews/round-01.md) | snapshot:tasks/artifacts/rename-beluga-permission-settings/evidence/b08d2f9d60a0707e0efa2deb9ae20bb3f1aa6585205b4dee89d326b8d01b2c49.json#b08d2f9d60a0707e0efa2deb9ae20bb3f1aa6585205b4dee89d326b8d01b2c49 | no blocking findings | 79e6fec0bde113828915b859643fa9a9ad4a2a5b36b0b4c7439a8854d582bb0f |

## Verification

- Passed: 最终审查后 check-evidence 验证44文件快照及 round-01 报告一致，codesign --verify --deep --strict 与 git diff --check 通过。T1–T3 实际页面/包/数据兼容证据保持当前；Self Assessment 与最终结果一致。独立审查无阻断发现，未运行测试，未授予系统权限。
