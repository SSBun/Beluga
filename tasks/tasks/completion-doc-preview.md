# F06.1 离线命令与参数文档预览

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:40) |
| Artifacts | [Artifacts](../artifacts/completion-doc-preview/) |
| Kind | Task |

## Plan

1. 从已解析的子命令和选项构造签名，保留规格声明的别名、分隔符、可选和可变参数。
2. 复用原生窗口位置试算，支持左右及下方布局。保留历史、片段、文件和缺少元数据时的现有描述。
3. 在通用设置中增加持久开关，复用设置通知与十语资源。构建并检查两种样式与空间回退。

## Execution Log

现有静态候选携带 args 和 name，解析注释包含命令路径。预览只读取这些信息，不调用命令或网络。原有 Classic 分离描述和 Modern 底栏保留为关闭预览时的行为。

浏览器检查发现生产构建入口等待动态模块，而该模块依赖入口导出的 Vite 预加载函数。改为桥接就绪后发起导入，让入口完成求值。复查面板正常挂载。

## Task Summary

两种样式共用内置规格预览，按空间选择右侧、左侧或下方。设置默认开启，关闭时沿用原有说明。未修改插入或执行路径。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 共用组件与位置试算，复用设置通知 | 依赖规格字段 |
| Stability | B | 生产构建和模拟窗口验证通过 | 未安装实测 |
| Completeness | A | 核对 Git 规格、两种样式、三种位置和关闭回退 | 未逐项检查所有规格 |

## Target
- [x] T1: Classic 和 Modern 随候选展示内置规格的说明、别名、参数类型和用法，适应可用空间并提供开关，不新增联网请求或改变插入行为。

## Result

- T1: 当前生产构建在 Ego Lite 暴露状态接口并模拟 IPC，Git --message 显示 -m 和用法。Classic 右侧和下方、Modern 左侧偏移 -298，长中文宽 292 高 230 可滚动，关闭后回退。十语 279 条、两套类型检查、pnpm build、Rust 离线构建、git diff --check 通过。保存和通知路径静态核对，未安装或运行测试套件。
- Review gate: Skipped — [no-subagent] 当前宿主未提供独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 跨窗口设置、生产入口与定位联动
- Snapshot: snapshot:tasks/artifacts/completion-doc-preview/evidence/bf097f12ade4baee9adc0cbba954e05fc596d4e90d224e7ee57bafcad59c99e4.json#bf097f12ade4baee9adc0cbba954e05fc596d4e90d224e7ee57bafcad59c99e4
- Evidence: T1 生产构建模拟窗口、Git 规格与静态检查
- Task fingerprint: 819e3502fe76c5d3ead8ad9dcf5cfd11d9ff6aefe516be9d6a860fe6e236f888

## Verification

- Passed: T1 构建、位置切换、中文长文、关闭回退和 Git 用法核对通过。原生保存仅静态核对。
