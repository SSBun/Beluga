# 浮动状态菜单验证

日期：2026-12-08。该增量对应用户确认的 T4，取代此前点击图标直接打开主窗口的交互。当前代码和最终应用包摘要见 [popover-verified.json](popover-verified.json)。原生两项菜单的早期证据只作历史记录。

## 实现与入口

托盘左/右键的 mouse-down 进入 `status_menu::show_menu`，显示同一个预先创建的 `status-menu` WebView。按点击位置选择显示器，在物理坐标中根据图标矩形定位并限制在工作区内。最终窗口为 320×240，透明圆角、置顶、跨工作区显示；失焦隐藏，前端 Esc 调用受限 hide 动作。主窗口关闭后继续隐藏常驻。

前端由 `index.html?status-menu=1` 加载 StatusMenu，显示应用身份、真实补全状态、快捷开关及检查更新、设置、退出。快捷开关调用原 `set_completion_enabled`，不增加第二份状态；保存、候选隐藏及按键拦截释放沿用原处理，事件同时通知主窗口和状态菜单。设置动作恢复原主窗口，退出沿用 `RunEvent::Exit` 清理 socket。

只允许 main/status-menu 调用直接补全开关；状态菜单动作和更新检查仅允许 status-menu。其他 main 专用入口不扩大范围。新 capability 仅授予事件监听和取消监听。

更新检查固定请求 `https://api.github.com/repos/SSBun/Beluga/releases/latest`，超时10秒；404表示暂无公开发布，403/429提示限流，其他网络/响应/版本格式错误独立反馈。semver比较带或不带v前缀的版本。当前只检查，不下载/安装。此地址来自用户此前确认的仓库目标；当前没有可读的公开发布。

## 实际运行检查

初版浮动菜单进程83254，窗口4025，尺寸320×272：

- 原生菜单栏点击出现浮窗，见 [popover-open.png](popover-open.png)。
- 实际在浮窗点击开关，显示关闭且 settings.json 的 `completion.enabled=false`；主窗口同步显示已暂停，见 [popover-disabled.png](popover-disabled.png)、popover-toggle.json 和 main-after-popover-toggle.json。
- 在主窗口重新开启，浮窗读回已开启；开关最终恢复原值true，见 main-toggle-back.json 及 popover-original-state.json/popover-verified.json。
- 实际点击“检查更新…”，显示“尚无公开发布版本”，见 [popover-update-result.png](popover-update-result.png)。
- 主窗口关闭后，通过调试器在实际 WebView 触发“设置…”按钮的 DOM click，沿 React 处理器、IPC、后端恢复主窗口4023，浮窗隐藏；没有创建第二个主窗口。见 popover-main-closed.json、popover-settings-dom.json、popover-settings-restored-dom.json。这项是实际应用内的编程触发，不称为原生鼠标点击。
- 同样触发实际“退出 Beluga”按钮处理器后，进程83254消失，broker.sock删除，辅助程序probe退出码1，见 popover-quit.json。

收紧尺寸后的中间构建进程61753，窗口4258，尺寸320×240：

- 最终原生右键事件命中 `show_menu`，事件位置为(3036,28)物理像素，随后窗口位于(1358,34)逻辑坐标。见 popover-click-breakpoint.log 与最终截图 [popover-final.png](popover-final.png)。调试器只短暂暂停后继续，并已detach。
- 该阶段存在左键释放事件未稳定到达处理器的观察，不能作最终左键通过证据。最终版改为按下时打开，另见下方当前版本检查。
- 实际 Esc 按键动作返回成功，随后浮窗不可见，见 popover-escape-action.json、popover-after-escape.json。
- 通过原生 AppKit 窗口焦点切换核对失焦隐藏：调试器读回浮窗 visible=true/key=true，将焦点交给主窗口后 key=false，继续事件循环后浮窗不可见。见 popover-native-blur.log、popover-after-native-blur.json。桌面外部鼠标点击因多工作区和驱动路由条件未形成独立稳定记录，因此只声明原生失焦路径已检查。
- 从 main 实际调用状态菜单动作和更新命令均被拒绝；从 autocomplete 调用直接补全开关也被拒绝。通过调试器在相应实际 WebView 调用 IPC，见 popover-main-guards.json、popover-candidate-guard.json。
- 此阶段进程存活、包内辅助程序probe退出码0、补全开关恢复原值；当前最终包摘要见 popover-verified.json。

最终当前包进程26045，窗口4452，尺寸320×240：

- 已将鼠标触发改为 Down，避免依赖该自动化路径中未稳定观察到的左键释放事件。新包重新构建并签名后，实际左键点击图标，500ms后仍观察到同一浮窗可见，位置(1358,34)，见 popover-down-left-open.json；当前截图为 [popover-current.png](popover-current.png)。
- 当前版原生 Esc 动作成功，之后窗口不可见，见 popover-current-escape.json 和 popover-current-escape-windows.json。
- 更新后的命令、持久化、状态同步、设置和退出处理器与上述已核验版本相同；当前再次核对源代码这些关键路径并保存源码/包摘要。触发时机、几何和工作区配置的当前运行观察单独列出，不将历史鼠标释放记录作为最终版证明。
- 补全开关原值、当前设置值、后台probe及构建内容身份均见 popover-verified.json。没有全量覆盖所有显示器/工作区组合。

初版与收紧尺寸版之间仅调整高度、反馈区和跨工作区显示，之后新增按下事件触发。补全、更新、设置和退出处理器未在其运行核验后改变。初次构建后的启动核对发现仍为旧实例29004，已通过正常退出后加载新包；后续重建在确认旧实例退出后进行，最新产物重建后单独签名。

## 构建与限制

`pnpm check`、`cargo check -p beluga --bins`、完整应用构建、重打包后的本地签名和 `codesign --verify --deep --strict` 均通过；新模块 rustfmt 和 `git diff --check` 通过。见 popover-cargo-check.log、popover-build.log、popover-rebundle.log 及最新 popover-down-build.log。未运行单元测试或测试套件。

目前没有公开发布可用于实测“有新版”与“已是最新”响应；这些分支经过静态追踪，不能称为已完成在线回归。关闭补全的候选隐藏/按键释放复用既有路径，但本轮没有重新验收权限后的真实候选交互。

本轮新增可信窗口控制权限、持久化状态同步、焦点/多屏定位及外部版本查询，按 R2 保留独立审查要求。当前主会话没有原生 subagent/subagents_enable 工具，未能派发新的独立只读 Reviewer；不能将此前 R1 豁免或主会话自检作为本轮独立审查。实现与自检已保存，任务不能标记完成。
