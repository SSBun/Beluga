# 修复设置窗口顶部拖动区域

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-07 19:53) |
| Artifacts | [Artifacts](../artifacts/fix-settings-window-drag/) |
| Kind | Task |

## Target
- [x] T1: 截图圈选的左侧顶部、右侧顶部空白及标题文字均可通过真实鼠标拖动移动设置窗口，保留导航、按钮与开关操作

## Scope

仅修复已确认的设置页目标中的窗口拖动交互。沿用 Tauri 2.12.7 官方拖动处理，只向 main 窗口授权 start-dragging，不扩大 autocomplete 的权限，不修改终端集成或系统授权。

## Plan

1. 复现旧包顶部拖动不移动，核对实际拖动脚本与能力配置。
2. 补全 main 专用能力和顶部拖动命中区域，完成类型检查与打包。
3. 通过真实鼠标手势比较窗口坐标，验证左侧空白、右侧空白和标题，以及导航与开关；记录结果并完成本次修复。

## Decisions

用户明确圈选并要求修复既有设置页的拖动行为，本次为原已接受界面目标的实施纠正，没有扩展产品目标。采用框架提供的 deep 拖动区域，不新增自定义拖动处理或前端依赖。当前请求未要求单元测试，使用类型检查、构建及实际 GUI 验证。

## Execution Log

### 001 — 复现与定位

旧包 PID 68266、窗口 78083，从右侧顶部 (500,20) 拖至 (580,65)，后台事件和前台 HID 手势均未改变窗口位置，仍为 (921,348)。实际 capabilities 缺少 start-dragging；左侧顶部是 sidebar 的 padding，没有拖动命中元素；裸拖动属性只接受元素自身命中，标题子元素不会触发。已核对本机 Tauri 2.12.7 的 drag.js，确认 deep 属性及交互元素阻断规则。

新增 main 专用拖动能力、左侧顶部空白拖动层，并将标题与品牌区设为 deep。会话聚焦工具仍绑定 MyWiki，实际调用失败；任务通过显式 Fig-Verge 工作区的 CLI 保存，未复制任务。

### 002 — 构建与真实手势验证

类型检查、打包和本地严格签名验证通过，最终应用已重新打开，PID 38613、窗口 78812。通过前台 HID 鼠标手势分别验证右侧顶部、左侧顶部、标题文字和品牌文字，窗口位移为 (80,45)、(-57,33)、(60,30)、(60,30)，窗口尺寸保持 940×690。证据为 [坐标核验](../artifacts/fix-settings-window-drag/evidence/拖动坐标核验.json)。

鼠标点按导航切换成功；补全开关先显示已暂停，再恢复开启。开关最初坐标落在按钮右边界，重新读取实际 AX frame 后改用中心点 (862,228) 完成验证，不据坐标误差认定产品故障。本次未执行单元测试。原多终端任务的授权/候选验收与 R2 审查义务独立保留。

## Task Summary

**设置界面**：[src](../../src/) 在侧栏顶部添加 58px 空白拖动层，将页标题及品牌区域改为框架支持的 deep 拖动命中，保留正常交互元素。

**窗口能力**：[capabilities](../../src-tauri/capabilities/) 添加只适用于 main 的 start-dragging 授权，未向候选窗口开放该能力。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | S | 直接复用固定版本框架处理，仅修改命中标记、顶部层和 main 专用能力，没有新增依赖或自定义事件处理 | 未发现与本次目标有关的不必要改动 |
| 稳定性 | A | 原问题已通过真实手势复现，四个修复点位均有实际位移；导航与开关点按、类型、构建及签名通过 | 未运行单元测试；本轮 GUI 证据仅覆盖本机 macOS |
| 完整性 | S | 圈选区域与标题均可拖动，相关控件正常，新包已打开 | 不替代原多终端任务未完成的候选验收与审查 |

## Result

- T1: 当前包 PID38613/window78812 的四次真实前台 HID 拖动分别移动 (80,45)、(-57,33)、(60,30)、(60,30)，覆盖圈选左右顶部、标题和品牌文字；尺寸保持 940×690。导航切换、开关关闭/开启实测通过。类型检查、打包与严格签名通过；本次未运行单元测试，详见 ../artifacts/fix-settings-window-drag/evidence/验证记录.md。
- Review gate: Skipped — R1 四项依据与实际 GUI 证据已记录，本修复没有独立审查义务；原多终端任务的 R2 Required 保留，未降级或跳过。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 本次仅恢复主窗口的标准拖动命中与自身窗口移动能力，范围明确且可通过原始鼠标路径直接比较。
- Snapshot: snapshot:tasks/artifacts/fix-settings-window-drag/evidence/1fdbb62eb641914c5435b4864eda5355c894854e8665df78e93101a4655fd779.json#1fdbb62eb641914c5435b4864eda5355c894854e8665df78e93101a4655fd779
- Evidence: Execution Log 001/002、Self Assessment、验证记录与拖动坐标核验。
- Result clarity: 用户明确圈定顶部区域；修复目标为恢复该设置窗口正常拖动，未扩大产品目标。
- Bounded impact: 仅 main 专用 start-dragging、顶部空白命中及标题/品牌 deep 属性；复用当前版本框架处理，交互元素仍阻止拖动。
- Low risk: 只允许受信任本地主界面移动自身窗口，位置可恢复；没有开放文件、网络或系统隐私权限，autocomplete 未获该能力。
- Sufficient verification: 旧包相同前台 HID 手势不移动；新包四处实际移动且尺寸不变，导航和开关真实点按正常；类型、构建及签名通过，本次未执行单元测试。
- Task fingerprint: 8d70c8b9ad7367363b81ecc8c3ea83c438fe88960db3427600b09b2360da680f

## Verification

- Passed: 当前文件与 23 文件快照一致；前台真实手势四处位移、窗口尺寸保持、导航及开关实际点按通过，构建及签名通过；未运行单元测试。
