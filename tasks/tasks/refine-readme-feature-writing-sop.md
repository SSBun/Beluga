# 完善README功能介绍文案规范

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-13 01:02) |
| Artifacts | [Artifacts](../artifacts/refine-readme-feature-writing-sop/) |
| Kind | Task |

## Scope

更新用户级github-readme-best-practices，不改Beluga代码、README或既有发行；保留当前工作区其他任务改动。规则覆盖定位、简短介绍及功能区，通用要求配Beluga表达示例，保留英语默认入口、十语言及真实限制。按用户规则执行既有存储备份，不改变配置或使用--replace。

## Execution Log

### 001 — 规则与示例更新

完整读取Agent SOPs维护指南和原README SOP，用户级文件由1.4升至1.5，日期2026-12-13。增加“应用介绍与功能文案：必须面向用户”，涵盖用途/收益、少量具体价值、简单文字、信息分区、轻量试用入口及事实/语言一致性；加入刚才Beluga五点示例并限定其他产品须替换真实功能。执行步骤、正文核心价值和领域验收清单同步指向该要求，无存储/备份通用流程混入正文。

### 002 — 发现与同步检查

官方SOP loader确认唯一用户级匹配、必需frontmatter完整且版本1.5。restore-cli未在PATH激活，使用既有本机构建的2.0.0 CLI入口运行，没有安装或改mise/存储配置。dry-run成功，既有目标为iCloud Drive/RestoreBackup，预览明确包含该SOP的modify。

### 003 — 同步阻断

两次真实backup均返回SOURCE_CHANGED：csl-agent-kit:configuration在复制期间变化；未使用--replace或暂停其他守护进程。最终status为MIRROR_DRIFT；源SOP与目标镜像SHA-256不同，确认该文件未同步。证据保存于evidence/verification.json。规则本地更新与发现有效，T2仍未满足，不能报告同步成功。

## Task Summary

**用户README SOP** [SOP目录](/Users/caishilin/.csl-agent-kit/sops/)：新增面向用户的应用介绍与功能文案要求、Beluga示例及对应验收项，版本1.5。

**维护记录** [tasks](../)：保存本地规则发现和两次同步失败的核对结果，不修改其他任务或备份配置。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 在原SOP相关步骤/正文/验收点直接整合规则，示例留在同一文件，无额外规则或竞争版本。 | 示例为表达参考，不是所有产品都应支持同样功能。 |
| 稳定性 | A | 原作用域和路由不变，官方loader正确发现用户版1.5，明确保留真实限制与安装风险。 | 备份源并发变化，正常同步无法完成。 |
| 完整性 | B | 用户要求的规则和示例已写入并可发现。 | T2存储同步失败，镜像仍是旧字节；任务保持Blocked。 |

## Block

- Reason: restore-cli正常backup两次均因csl-agent-kit:configuration复制期间变化而失败（SOURCE_CHANGED）；status仍报MIRROR_DRIFT，目标SOP哈希与源文件不一致。
- Unblock when: 该配置源在一次正常backup期间保持稳定，backup成功且status核对本SOP无差异，源/镜像字节一致；不修改存储配置或使用--replace。

## Target
- [x] T1: 用户级README SOP明确功能介绍应使用简单的用户收益表达，含适用示例和验收要求，保留事实与限制约束。
- [ ] T2: SOP规则可被发现且按既有配置完成存储同步，结果与未完成项有证据。

## Result

- T1: 用户级SOP已更新为1.5（2026-12-13），新增应用介绍/功能区六类表达规则、Beluga五点示例及对应步骤/验收项；官方loader唯一正确发现用户版，引用/粗体/空白检查通过。
