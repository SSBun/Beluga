# 明确 README SOP 的默认英语入口规则

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-10 18:23) |
| Kind | Task |

## Target

- [ ] T1: 用户级 README SOP 明确根 README.md 默认使用英语，保留完整翻译与显式例外，并完成配置存储同步。

## Execution Log

已完整读取 agent-sops 维护指南与用户级 github-readme-best-practices。将 SOP 升级为 1.2（2026-12-10），在多语言规则中明确：根 README.md 默认必须使用英语，不随聊天语言、默认写作语言或受众自动改变；其他语言保留完整译本，只有用户明确指定时采用另一默认语言。同步更新描述与完成检查项，保留已有语言冲突处理和其他要求。

sop-summaries.sh 正常发现用户级 SOP，无重复定义诊断。未运行单元测试或项目测试套件。

PATH 未提供 restore-cli，找到现有 Node 22.22.2 安装下的执行文件，未安装或升级工具。依次运行非交互 backup --dry-run、backup、status，既有目的地为 iCloud RestoreBackup。前两项均报 UNSUPPORTED_SOURCE_TYPE（csl-agent-kit:configuration），status 报 MIRROR_LAYOUT_MISMATCH（Mirror contains unexpected entries）。没有修改存储配置或使用 --replace。

## Task Summary

默认英语规则已经本地落盘并可被 SOP loader 发现。所改 SOP 尚未成功同步到配置的备份存储，不能声称同步完成。

## Block

- Reason: 既有 restore-cli 不能备份 csl-agent-kit:configuration，镜像布局检查也失败。默认英语规则已更新，但存储同步未完成。
- Unblock when: 现有配置的该来源可正常备份，镜像状态可校验，然后重跑 dry-run、backup、status，并确认本 SOP 无剩余差异。存储配置变更或 --replace 需要单独明确授权，本次不执行。

## Self Assessment

- 简洁性 A：仅补充默认英语规则、发现描述、版本日期和对应完成标准。
- 稳定性 A：完整读取并保留原有要求，SOP 发现检查通过。
- 完整性 B：规则修改完成；用户级 SOP 规定的存储同步因既有工具与镜像问题未完成。

