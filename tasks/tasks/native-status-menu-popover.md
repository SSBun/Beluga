# 使用原生 macOS 弹出容器与玻璃材质呈现状态菜单

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-09 11:07) |
| Artifacts | [Artifacts](../artifacts/native-status-menu-popover/) |
| Kind | Task |

## Alignment

用户接受了原生AppKit容器与NSVisualEffectView、继续复用React内容的方案；随后明确要求无箭头玻璃面板、缩小全部图标与文字，文字以13pt为准。当前采用原生NSPanel实现无箭头外观，取代带箭头的NSPopover；开关、更新、设置、退出及后台常驻继续保留。

## Plan

1. 用小型AppKit桥接管理NSStatusItem与无箭头NSPanel；macOS26按运行时类存在性使用NSGlassEffectView Clear，旧系统回退NSVisualEffectView。原WebView与IPC仍由Tauri持有，对象只在主线程访问。
2. 原生Clear Glass继续提供透色/模糊，React内容底层为55%烟黑色，文字保持不透明；面板280×160、文字13pt、图标20pt；状态文本单行省略且保留完整title。删除底部反馈区，版本和查询状态放更新行右侧，说明使用tooltip和无障碍公告。面板左边缘锚定图标区域，顶部紧贴菜单栏下方。
3. 构建、签名、启动实际包，核对原生层级与视觉，验证实际命令、开关双向同步、设置、退出、Esc/外部点击/再次点图标及后台服务。
4. 原生视图重挂载与生命周期按R2预期准备独立审查。当前会话缺少原生fresh/read-only subagent工具，先完成可执行实现和自检，不能以自检替代独立审查。

## Execution Log

已读取现有入口、窗口事件、状态控制与React内容，并核对AppKit/窗口SOP。项目未覆盖minimumSystemVersion，Tauri配置schema默认10.13；采用的NSPopover、NSVisualEffectView Menu材质和VibrantDark均为此前已支持的公共API，未引入仅新SDK可用的Liquid Glass接口。

已移除原托盘feature与手工像素定位，改用显式持有的原生StatusItem/action target以及Popover；WebView通过Tauri保证主线程的with_webview回调迁入原生材质视图，保留原IPC及窗口标签。移除原宿主窗口失焦隐藏分支，关闭由Transient Popover处理；设置/隐藏动作派发到主线程，退出时先解除原生target并移除图标，再保留socket清理。Rust检查及类型检查已通过，正在构建实际应用包。

初版NSPopover的Down动作会立即收起，改为原生按钮Up动作后实际打开成功。用户观察后明确要求无箭头、紧凑13pt；NSPopover没有公开隐藏箭头的接口，因此改为公共NSPanel接口与原生材质、原生layer圆角，不使用私有KVC。更新后的NSPanel桥接Rust检查通过，待实际包核验。

### 追加修订：Clear Glass、紧凑更新行与左对齐

用户指出实际普通Menu材质仍偏实色，要求真实透明玻璃、删除底部空白，新版本放在更新按钮右侧，面板左上角对齐图标。当前macOS26.5.1支持NSGlassEffectView Clear样式（已读SDK公共头文件），主路径改用该原生玻璃；旧系统仅保留Popover材质回退。WebView作为glass.contentView，避免不受保证的普通subview层级。高度208→160，删除底部反馈节点，更新版本/检查/错误状态只占原更新行，完整说明保留tooltip与屏幕阅读器公告。x改为图标点击区域左边缘，y紧贴图标下方；保留屏幕工作区限位。Rust与类型检查已通过，待实际包核验。原R2 Required与Esc检查限制继续保留。

### 上一轮自检

已用实际鼠标完成面板开关关闭并验证主窗口暂停，主窗口按钮恢复后面板同步开启；更新、设置、退出经过实际React处理器和IPC核对。PID81799上通过新截图模板匹配图标，实际点击主窗口标题栏使原生面板从可见变为隐藏。原设置true已恢复，当前后台probe=0。最终PID35955的法语面板读回所有文字13px、应用图标20px、viewport280×208、网页背景透明。

并行多语言/CLI工作重启并重新构建了应用，保留其改动；按实际PID分别记录证据。源码、包与检查摘要见验证记录.md及verified.json，不能把不同进程写成连续验收。Esc实际键盘投递受到工具焦点识别限制，未视为通过。当前缺少独立只读Reviewer，保存结果后阻塞，不降级R2。

### Clear Glass修订自检

当前macOS26.5.1最终包进程4485读回NSGlassEffectView/Clear=1、窗口alpha1、窗口及WK内容非opaque。临时三色背板验证透光与模糊，已关闭并随前一检查进程退出；最终预览通过非key呈现避免截图工具导致自动收起，截图后调用真实hide命令恢复常态。最终280×160，无底部反馈节点，导航底151，仅余9pt正常内边距；模拟新版v9.9.9位于更新行右侧且不增高，fetch立即恢复，真实查询为暂无发布并显示—。20种开/关本地化文本测量均不增加高度。实际面板x1506、y30与图标点击区域/菜单栏下缘对齐。见ClearGlass修订验证.md、clear-final-*.json和clear-glass-preview.png。类型/Rust/构建/签名检查通过，未运行测试套件。

### 深色玻璃修订

用户要求深色玻璃。实测系统tintColor会提升亮度，最终保留原生Clear Glass，在内容底层使用rgb(8 10 14 / 55%)烟黑遮罩；窗口alpha仍为1，文字完全不透明，背景仍由原生玻璃模糊/透色。布局和控制不变。原R2审查义务继续保留。

最终深色包进程90083已启动，背景读回rgba(8,10,14,0.55)、内容和文字opacity均1、字体13px、viewport280×160、无底部反馈节点。桌面合成预览smoke-glass-preview.png显示烟黑玻璃并保留背后颜色；截图后通过hide命令恢复正常隐藏状态。完整构建与签名通过，仍未运行测试套件。

### 系统权限状态修订

用户要求在面板增加系统权限状态。复用app_status中由AXIsProcessTrusted只读取得的accessibility布尔值，不增加新权限检测或申请。新增一行辅助功能权限，加载中/已授权/未授权使用既有十语言文案，随打开菜单与获得焦点刷新；深色玻璃与其余布局不变。高度160→186仅增加实际26pt行，不新增底部留白。

## T2 Checkpoint

已核对状态双向同步、更新反馈、主窗口隐藏与恢复、退出清理及外部鼠标点击收起，见验证记录.md的PID/方法/证据表。Esc的源处理仍存在，但实际按键核验受焦点投递限制；T2保持未勾选，不把已完成的鼠标收起代替全部原键盘交互验收。

## Task Summary

**原生呈现**：[macos.rs](../../src-tauri/src/status_menu/macos.rs) 使用公共NSGlassEffectView Clear与版本保护，旧系统回退模糊材质；管理无箭头NSPanel、原生菜单栏按钮及对象生命周期；[status_menu.rs](../../src-tauri/src/status_menu.rs) 保留受限命令和隐藏宿主的IPC，并将设置/隐藏操作派发主线程。

**紧凑内容**：[style.css](../../src/style.css) 使用13pt文字、20pt图标和紧凑开关，页面背景透明；[StatusMenu.tsx](../../src/StatusMenu.tsx) 保留状态控制和打开事件刷新，并保留并行加入的多语言能力。

**入口与说明**：[app.rs](../../src-tauri/src/app.rs) 移除宿主失焦控制、退出时清理原生对象；依赖与菜单说明同步更新。主窗口关闭继续隐藏，明确退出清理后台socket。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用现有状态、React和原生桥接，材质/定位/单行反馈直接对应需求，没有增加下载器或新设置。 | 新系统玻璃与旧系统模糊需要两个明确分支。 |
| Stability | B | 透明合成、真实IPC查询、版本模拟排版、20种文本高度及类型/Rust/构建/签名均有证据。 | Esc真实按键与独立生命周期审查仍缺证据，不能保证全部键盘上下文。 |
| Completeness | B | 本轮透明玻璃、无底部空白/右侧版本、左上锚定全部已核验。 | 原任务T2的键盘复核和R2独立审查尚未完成。 |

## Block

Reason: 系统权限状态已实现并在真实进程核对。整体原生菜单已有R2 Required及Esc实键复核义务，当前缺少原生fresh/read-only Reviewer入口；新增只读状态行不解除这些义务。

Unblock when: 恢复Reviewer能力后刷新源/包/运行状态，补充Esc实键复核，并按csl_review_config的精确launch.model进行fresh只读审查和反馈处理。

## Target
- [x] T1: 状态菜单使用 AppKit NSPanel 和系统原生透明玻璃呈现无箭头面板、圆角和清晰边界，React 内容继续复用。
- [ ] T2: 保留真实补全状态与快捷开关、更新、设置、退出及关闭主窗口后的后台运行；核验弹出和收起行为。
- [x] T3: 面板文字统一13pt，应用图标、开关和布局同步缩小，保持各操作可见可用。
- [x] T4: 当前支持的macOS使用真正Clear Glass材质，核对原生视图类、Clear样式与透明内容；不将普通实色菜单材质视为满足。
- [x] T5: 删除底部空白和独立反馈区，有新版本时在检查更新按钮右侧显示版本，其他反馈不增加面板高度。
- [x] T6: 面板左边缘对齐状态图标点击区域左边缘，顶部紧接图标下方，靠近屏幕边缘时保留限位。
- [x] T7: 使用烟黑色半透明玻璃，仍保留透色和模糊，文字保持完整不透明，布局与定位不变。
- [x] T8: 浮动面板显示辅助功能系统权限的真实授权状态，复用多语言和打开刷新；保留深色玻璃、13pt、紧凑布局，不申请或修改授权。

## Result

- T1: 最终NSGlassEffectView Clear=1、alpha1、窗口/WK非opaque；三色背板实际透光模糊并已移除，正常预览clear-glass-preview.png。见clear-final-native.json和ClearGlass修订验证.md。
- T3: 最终13pt文字、20pt图标保留，20组本地化开/关状态均不增高，见clear-final-language-layout.json。
- T4: macOS26.5.1实际Clear Glass类/样式已读回，三色背景合成截图clear-glass-transparency.png可见透色模糊；旧系统仅编译核对回退。
- T5: 最终viewport280x160、无底部反馈节点，退出项下方正常9pt内边距；模拟新版v9.9.9在更新行右侧，总高度160，随后恢复真实查询—与tooltip。见clear-final-fixture-layout.json和clear-final-real-layout.json。
- T6: 面板实测x1506/y30，与状态图标区域x1505（AX边框差1pt）及菜单栏下缘对齐；见clear-capture.json和clear-glass-preview.png。
- T7: 最终90083真实样式为rgba(8,10,14,0.55)，内容/文字opacity1，原生Clear Glass继续提供模糊透色；280x160及13pt不变。见smoke-state.json、smoke-glass-preview.png、深色玻璃修订.md。
- T8: 真实进程501的app_status.accessibility=false与菜单“未授权”一致；新增26pt行、字体13px、280x186且底部仍9pt内边距；permission-status.json、permission-status-preview.png、系统权限状态验证.md。未申请/修改权限，既有打开刷新与多语言复用。
- Review gate: Required — fresh只读Reviewer入口仍不可用，保留既有Required，不以自检替代。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 保留原生桥接整体R2及既有Required；局部只读权限展示不解除整体审查义务。
- Snapshot: snapshot:tasks/artifacts/native-status-menu-popover/evidence/2b0f2c53d8ad404357b1b68790f1393da2a43555f0e8f6587d7088e7fb5c8873.json#2b0f2c53d8ad404357b1b68790f1393da2a43555f0e8f6587d7088e7fb5c8873
- Evidence: 当前Result、Self Assessment及系统权限状态验证.md；新增行实测通过，整体原审查/Esc限制保留。
- Task fingerprint: 283b7f9a5992a74684ce06e36adf97015e0c31c36ac67bac60d8e1e51f0bddd7
