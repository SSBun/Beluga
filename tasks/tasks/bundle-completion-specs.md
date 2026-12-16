# 随版本内置补全规格并移除运行时 CDN 依赖

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:27) |
| Artifacts | [Artifacts](../artifacts/bundle-completion-specs/) |
| Kind | Task |

## Plan

1. 校验固定版本 npm 包，生成可复现的逐文件压缩资源、路径表、图标及原始许可。
2. Rust 按需解压精确路径，移除解析器和图标的外部规格服务回退。保留用户本地规格和显式开发模式。
3. 核对全量资源、无缓存加载、版本化子规格与缺失行为，更新维护说明和用户文档。

## Execution Log

@withfig/autocomplete 2.692.3 下载包 SHA-512 与 npm 元数据一致，index.json 与本机既有 Amazon Q 索引一致。包内 LICENSE 为 MIT，package.json 标注 ISC，保留两份原始信息。另发现 Classic 图标加载依赖同一服务。

已将规格资源按文件压缩，直接编入 Rust，图标和许可随 Vite 构建。移除 Rust 下载缓存逻辑、解析器 CDN 回退和规格服务 CSP 许可。保留显式开发模式与用户本地规格。同步更新架构及十语使用文档。

## Task Summary

固定 @withfig/autocomplete 2.692.3，包含 1,484 个索引项、6 组版本规格、1,487 个 JS/JSON 文件和 49 个图标。后续仅在版本维护时主动更新。原有旧缓存未改动。动态生成器调用的外部工具可能自行联网。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | Rust 内嵌压缩文件与路径表，按需读取，应用启动不下载 | 生成工具需 Python 3.9 以上 |
| Stability | A | 逐文件核对上游、校验全量资源和空 HOME 下原生读取 | 未签名打包或安装 |
| Completeness | A | 普通、嵌套、版本化、特殊名称和缺失项均有验证 | 浏览器桥接为模拟，未执行各规格的全部动态生成器 |

## Target

- [x] T1: 下载可随应用再分发的完整补全规格并内置，运行时不依赖外部规格服务，支持后续版本手动更新，验证离线加载与缺失回退。

## Result

- T1: 官方归档 SHA-512 匹配，1,487 份文件逐字节一致，Vite 输出图标与归档一致，原本机 49 份 JS 缓存与新版规格一致。独立编译原生读取模块，在空 HOME 下读取全部 1,484 条，拒绝不存在及越界路径。Ego Lite 加载真实解析器构建，模拟本地桥接且阻断 fetch，读取 git commit --amend、aws/s3、g++、docker、pnpm、az/2.53.0。缺失桥接或未知名称返回 false，未观察到外部资源请求。pnpm build、pnpm check、补全类型检查、锁定依赖的离线 Rust 构建、资源校验及 git diff --check 通过。未运行项目测试套件。
- Review gate: Skipped — [no-subagent] 当前宿主没有独立只读子代理调度工具，未执行独立审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 涉及第三方可执行规格、运行时读取和打包资源变更。
- Snapshot: snapshot:tasks/artifacts/bundle-completion-specs/evidence/f8cba5fb69529138219f11b09e8a577aad3676e0750078ace7f324725839cec7.json#f8cba5fb69529138219f11b09e8a577aad3676e0750078ace7f324725839cec7
- Evidence: T1 含全量归档核对、空 HOME 原生读取与模拟桥接离线解析证据。
- Task fingerprint: 09c5bd83113218bff49c9132a8af4f2cc02ea36bb0981884744ce7efd5205556

## Verification

- Passed: 原生全量读取与前端样例导入通过，内置图标、许可及手动更新脚本核对完成，前后端构建与离线校验通过。
