# 接入鲸尾应用图标并推荐海洋动物名称

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 12:37) |
| Artifacts | [Artifacts](../artifacts/integrate-whale-icon/) |
| Kind | Task |

## Target
- [x] T1: 将用户提供的鲸尾素材接入应用包及应用界面的品牌图标，保留原始素材并核验显示与打包
- [x] T2: 结合鲸尾形象给出海洋动物名称建议；名称未选定前保留 Fig-Verge 标识
- [x] T3: 按用户最新要求和 Apple 图标 SOP 修正双层底板与裁边，保留完整鲸尾、浪线及玻璃边框；传统位图与原生输入分开处理，核对实际包和运行中图标

## Scope

使用用户给出的两张 PNG 完成品牌资源接入和命名建议。原图按字节保留，不重新生成图案。允许清理面板外杂点、移除外围画布并生成格式适配资源，不以满幅为由裁掉主体或高光边框。沿用应用身份、运行目录和现有终端功能。名称建议不等于重命名授权。

## Plan

1. 测量原图 alpha 与真实面板范围，归档输入；区分传统 PNG/ICNS 和原生背景输入。
2. 接入界面与应用包资源，在隔离目录检查完整边框、明暗背景与小尺寸表现。
3. 编译原生资源、重封装与严格签名，验证系统文件及实际运行图标；保存命名建议和复现证据。

## Execution Log

用户先指出传统资源出现白色套底，随后指出满幅中心裁切又削掉面板边缘，并要求按 Apple 图标 SOP 重新处理。撤回此前两种不充分的验收结论。最新目标沿用同一图标任务，名称与应用身份没有扩展。

已读取 Apple 图标 SOP、macOS recipes 和 Apple 当前官方 HIG 文档正文。1254 × 1254 原图的 50% alpha 外接框是 `1123x1112+63+68`，旧 1120 中心裁切会切到可见边缘。新外围框为 `1144x1144+55+52`，处理后可见宽高不变，完整边框保留。

传统母版采用 1024 透明画布及 864 等比内容框；原生输入使用完整面板加同色系不透明背景，不沿用传统边距或新增圆角遮罩。本机传统候选仍套白底，因此当前系统资源由 Icon Composer 容器和 actool 编译；这是单张位图背景适配，不是重绘或拆分的真实鲸尾多图层。增加固定原图哈希的候选生成脚本，输出隔离目录，不自动覆盖原图和项目。

资源编译、PNG 尺寸与 alpha、类型检查、包内资源一致性、严格签名检查通过。复用已有包代码进行独立重封装，正常退出本会话启动的调试实例后启动验证包，再同步常用包并启动。当前包约 51.39 MiB，PID 97525、主窗口 83514，引擎已就绪。本轮未重新编译 Rust/前端代码，也未运行单元测试。

常用包原路径曾返回旧图标；核对新包内容后仅更新时间并重新注册这个应用包，未清理全局缓存或重启 Dock/Finder。最终系统文件图标与运行中图标哈希均为 `881ab77f49e656339e3d364d13bfe7204a44514524abb35c8b0defd0ee200fde`。已查看完整边框、明暗合成和 16/32/64/128 像素对照；未取得 Dock 整体截图，未将系统接口结果冒充 Dock 所有显示模式实测。

两份原图保留原哈希，界面品牌图和授权引导备用图沿用此前已接入的 PNG，图片不可拖动。推荐 Beluga，备选 Humpback、Balaena；未核查名称占用，也未重命名。原生授权拖动任务的 Blocked/R2 Required 义务保留，当前应用仍显示等待辅助功能授权。没有提交本轮 Git 改动。

会话 task_focus 绑定 MyWiki，不能识别 Fig-Verge 任务；持续使用显式 Fig-Verge 工作区 CLI 管理同一记录。

## Task Summary

当前采用保留完整面板的两套图标输入，更新原生源文件、Assets.car、传统 PNG/ICNS、复现脚本与素材说明。界面接入、原图保存及海洋动物命名建议已完成。常用调试包已启动，系统与运行中图标一致，无额外白色套底。当前证据见[验证记录](../artifacts/integrate-whale-icon/evidence/验证记录.md)，旧构建日志和旧图标仅作历史参考。

## Self Assessment

| 维度 | 评级 | 依据和证据 | 限制 |
| --- | --- | --- | --- |
| Simplicity | A | 沿用 PNG、iconutil、Icon Composer、actool 与现有签名流程；固定输入哈希的单脚本输出候选，未引入运行时依赖或改动补全逻辑 | 本机两种格式的系统处理不同，需要分别保留传统与原生输入 |
| Stability | A | 原图哈希、可见边界、尺寸/alpha、资源编译、类型、包内资源及严格签名均已检查；常用包启动后系统与运行进程图标哈希一致，见 SOP 证据 | 未重新编译主程序，未运行测试套件；旧 macOS 与全部系统着色模式未实测 |
| Completeness | A | T1 原图、界面与包资源接入，T2 海洋动物命名建议，T3 完整面板与系统/运行中图标均有观察证据；旧套底和裁边方案已撤回 | 没有 Dock 整体截图；命名未作可用性核查，重命名与原生授权拖动不属于本轮完成条件 |

## Result

- T1: 两张原图哈希保持不变；品牌界面与包资源已接入，常用调试包已启动且引擎就绪，包内图标与源资源一致。
- T2: 已保存 Beluga 首选、Humpback/Balaena 备选；当前仍为 Fig-Verge，没有重命名或声称名称可用。
- T3: 依据实际 alpha 边界保留完整面板，分别提供传统位图和不预遮罩的原生背景；实际常用包系统图标与运行中图标哈希一致，完整边框和小尺寸已查看，没有白色套底。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅图标资源、格式适配与候选生成工具的低风险修改；不改补全逻辑或系统授权。
- Snapshot: snapshot:tasks/artifacts/integrate-whale-icon/evidence/d3e292434f704cb72ba1130699cdc474c4ab7308d68457c393015dbae794a4db.json#d3e292434f704cb72ba1130699cdc474c4ab7308d68457c393015dbae794a4db
- Evidence: tasks/artifacts/integrate-whale-icon/evidence/验证记录.md；SOP-包与素材核验.json；SOP-运行窗口.json。
- Result clarity: 用户纠正明确要求完整面板并遵循 Apple 图标 SOP，裁边和套底可通过原图边界与实际系统图标直接比较。
- Bounded impact: 范围限制在两份已归档素材、品牌引用、macOS 图标资源与本地调试包；原图不变，有旧包备份。
- Low risk: 候选隔离生成，固定原图哈希，使用标准图像/资源编译与现有签名流程，没有业务逻辑和凭据写入。
- Sufficient verification: 实际解码尺寸与 alpha、完整边界、明暗与小尺寸、actool/assetutil、类型检查、严格签名、包内文件及运行进程图标均有证据；未跑测试，旧系统与所有着色模式未实测。
- Task fingerprint: f4e950297aae79b37781138f5bd3764b1e259e442d758daf108e831d41f7b3ae

## Verification

- Passed: 当前常用包源资源仍一致、严格签名复核通过，PID 97525 确认为该包；最终系统与运行中图标均为 881ab77f49e656339e3d364d13bfe7204a44514524abb35c8b0defd0ee200fde。Self Assessment 与最终观察相符；没有 Dock 整体截图，不宣称全部模式验收。
