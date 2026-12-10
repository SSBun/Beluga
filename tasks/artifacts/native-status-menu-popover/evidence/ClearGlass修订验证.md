# Clear Glass、紧凑更新行与左对齐修订

本文件取代上一轮“普通Menu材质即为玻璃”的外观结论。用户截图显示先前材质偏实色，不能只用类名或配置声称满足透明要求。

## 实现

- macOS26主路径使用公共 `NSGlassEffectView`、Clear样式1，WKWebView放入其 `contentView`。运行时检查类是否存在，旧系统回退为NSVisualEffectView Popover模糊材质；不硬链接新系统类，也不调整私有CAFilter。
- 面板背景透明、isOpaque=false、alphaValue=1；WebView不透明标志为false，HTML/body/root/菜单背景均透明。文字不随窗口整体降低不透明度。
- 面板280×160，文字13pt，图标20pt。移除底部反馈区；新版本号、检查中、错误/无发布结果只占更新行右侧，完整说明保留tooltip和无障碍公告。
- 面板x使用图标按钮区域左缘，y紧贴按钮区域下方，保留屏幕工作区限位。较长状态保持单行省略并提供完整悬停文本。

## 实际证据

| 项目 | 检查与结果 |
| --- | --- |
| 真实材质 | 最终进程4485读回NSGlassEffectView、Clear=1、圆角12、窗口alpha=1、窗口和WK内容均非opaque。见clear-final-native.json。 |
| 透明合成 | 进程17584在同一面板背后放置临时三色窗口，桌面截图可见颜色透过并在交界处产生模糊过渡。见clear-glass-transparency.png。未降低整个窗口或文字alpha。背板随后关闭，最终新进程4485未创建测试窗口。 |
| 正常外观 | clear-glass-preview.png为最终4485的真实桌面合成预览；为避免截图工具改变焦点而收起面板，使用公共orderFrontRegardless作非key呈现。正常产品仍通过图标调用makeKeyAndOrderFront。截图后通过真实hide命令恢复隐藏。 |
| 无底部空白 | clear-final-fixture-layout.json读回viewport280×160、scrollHeight160、底部反馈节点0、导航底151，剩余9pt为正常内边距。 |
| 新版本靠右 | 临时拦截本页面的一次check_app_update传输，模拟available/9.9.9，再触发真实React按钮；版本v9.9.9位于同一更新行右侧，x225.125、right264，标签right77.984，行高26且总高度不变。见clear-final-fixture-action.json及clear-final-fixture-layout.json。此结果仅为布局模拟，不代表真实公开发布。 |
| 恢复真实查询 | fetch在按钮触发后立即于finally恢复；随后真实查询返回暂无公开发布，右侧为—，底部仍无反馈区。见clear-final-real-layout.json。测试计数随后删除，见clear-final-cleanup.json。 |
| 左上锚定 | clear-capture.json中实际面板x1506、y30、宽280、高160；同一应用图标AX区域x1505、y3、宽26、高24。左缘差1pt属AX外框与按钮区域边界差异，顶部紧接30pt菜单栏下缘；不再居中偏移140pt。 |
| 多语言紧凑度 | 20组开启/关闭状态文本在实际WebView内临时测量，均scrollHeight160、导航底不超过152；语言偏好没有改变。见clear-final-language-layout.json。 |

三色背板首次图像未加载，未将那次黑色截图作为透明度结论；改为可读取的临时图片后取得了有效三色合成。诊断背板、渲染夹具均为本机验证内容，不进入应用源码或应用包。

## 构建、身份与限制

类型检查、Rust编译检查、完整Tauri应用构建、本地签名和deep/strict签名核验通过；未运行单元测试或项目测试套件。最终源码、包和证据身份见clear-verified.json。旧系统回退分支只做编译/静态核对，未在旧系统运行。

本轮三项修订已有直接证据。原任务的Esc实际键盘验证仍受非激活面板焦点识别限制，独立R2审查仍缺少原生fresh/read-only Reviewer工具；保留Required与Block，不把上述布局/透明度检查写成整项最终验收。
