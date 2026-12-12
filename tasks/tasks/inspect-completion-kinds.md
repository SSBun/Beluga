# 核查补全候选分类能力

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 11:36) |
| Kind | Task |

## Target
- [x] T1: 依据当前实际候选生成至渲染链路，说明 Beluga 能否区分命令、选项、参数、文件和目录及其限制。

## Scope

仅核查当前源码与已安装依赖，不修改设计或产品。

## Decisions

用户本轮询问实际数据分类能力，HTML 示例不作为产品能力证据。

## Execution Log

### 001 — 当前生成与消费链路

核查工作区 HEAD 2250f84 及当前文件。suggestions/index.ts 将规格子命令标为 subcommand、选项标为 option、静态参数标为 arg；parseArguments.ts 的首词候选也标为 subcommand，受 FIRST_COMMAND_COMPLETION 设置控制。filepaths/folders 模板转换至已安装 @fig/autocomplete-generators 2.4.0，其 ls -1ApL 结果按尾随斜杠标为 file/folder。脚本生成器缺省 arg，类型可选；历史候选单独标为 history。state/index.ts 合并规格与生成器结果，历史专用模式可替换候选，过滤排序后传入 App.tsx 的 Suggestion，再传入 SuggestionIcon；渲染器已有按分类映射图标的逻辑，但显式 icon 优先。根命令与子命令共享 subcommand；TSX/JSON/图片等细分需额外按文件名规则选择。无规格或缺描述不保证生成预览中的语义短说明。结论为当前静态调用链证据，未运行真实终端或测试。

## Task Summary

没有修改产品或预览文件，仅交付当前候选分类能力的会话说明。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 聚焦生成、状态合并与图标消费链路，无产品修改。 | 不作整个补全引擎审计。 |
| Stability | A | 已检查图标优先级、类型缺省、历史替换和首词设置条件。 | 静态源码证据，未验证当前安装包运行状态。 |
| Completeness | S | 已回答主要候选类型及根命令、子命令、细分文件和描述的限制。 | 未对每个外部规格逐一验证；不保证所有候选类型完整。 |

## Result

- T1: 已静态追踪规格/文件生成器→状态合并和历史替换→App→Suggestion→SuggestionIcon，确认subcommand、option、arg、file、folder分类及缺省、显式icon优先、历史和文件细分限制。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读调查，仅任务记录变更。
- Snapshot: 工作区HEAD 2250f84及本轮读取的当前源码、已安装@fig/autocomplete-generators 2.4.0。
- Evidence: Execution Log 001中的实际生成与消费链路。
- Task fingerprint: b7c2af7dfed0c0a04817570e66ad52c3efb982f555a4a689490ae424a25d02a5

## Verification

- Passed: 结论限定为当前源码静态链路；未改产品、未运行测试或宣称当前安装包运行已验证。
