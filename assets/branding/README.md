---
title: Beluga 鲸尾品牌素材
type: doc
created: 2026-12-08
updated: 2026-12-10
---

# Beluga 鲸尾品牌素材

Beluga 已采用既有鲸尾图标。README、设置界面与分享封面沿用同一品牌，不重新生成图标。项目入口见[项目 README](../../README.md)。

两张原始 PNG 均为用户提供的 1254 × 1254 素材，按字节保留。当前方案按 Apple 图标 SOP 区分传统位图与 Icon Composer 输入。原图中的鲸尾、浪线和玻璃面板作为完整画面保留，不重新生成图案。

此前中心裁取 1120 × 1120 的做法会切到面板边缘，已撤回。不能为了让图标满幅而裁掉原图已有的高光边框。

## 原图与当前资源

| 文件 | 用途 |
| --- | --- |
| [完整图标原图](originals/whale-tail-app.png) | 原始鲸尾玻璃面板，SHA-256 为 `61149f8e6e134b29349de356a7887443bbac4ebc695127b71611c32827a485b6` |
| [独立鲸尾原图](originals/whale-tail-mark.png) | 原始独立鲸尾，SHA-256 为 `2d6e50e2df5ea766c2b8bf3c740dd105bfed01a4b158d1d77492a34b97fa7c2e` |
| [界面图标](../../src/assets/app-icon.png) | 设置侧栏、通用页、关于页；保持此前已接入的完整图案 |
| [备用鲸尾](../../src/assets/whale-mark.png) | 授权引导读取系统应用图标前的备用标识 |
| [传统 PNG 母版](../../src-tauri/icons/icon.png) | 1024 × 1024 RGBA，保留原有圆角与透明轮廓 |
| [传统 ICNS](../../src-tauri/icons/icon.icns) | 从传统母版生成，包含 16/32/128/256/512 point 及对应 @2x 图层 |
| [原生图标源文件](../../src-tauri/icons/AppIcon.icon) | 包含一张满版、不透明、未经额外圆角遮罩的背景位图 |
| [原生编译资源](../../src-tauri/icons/Assets.car) | Xcode 26.2 actool 编译；由当前 macOS 通过 AppIcon 名称加载 |
| [处理脚本](../../scripts/prepare-apple-icons.py) | 仅向隔离候选目录输出结果，不自动覆盖项目图标或原图 |

## 两条处理路径

### 传统 PNG 与 ICNS

原图在 50% alpha 阈值下的可见范围是 `1123x1112+63+68`。本次使用 `1144x1144+55+52` 的外围裁切框，只移除画布外沿，完整包含该可见范围。清理面板外游离杂点时，将保留区域与原始 alpha 相交，不把透明轮廓铺成黑底或白底。

把完整裁切框等比缩为 864 × 864，居中放入 1024 × 1024 透明画布，名义外边距为 80 像素。面板自身的透明过渡仍保留；最终 50% alpha 外接框为 `848x840+86+92`。864/80 是本 SOP 的经验起点，不是 Apple 对所有图标的固定尺寸要求。

### 当前 macOS 原生图标

本机对传统候选仍额外合成白色底板，因此没有把传统透明母版直接塞入 Icon Composer，也没有把其 80 像素边距沿用到原生图层。

原生输入同样保留完整的 1144 × 1144 面板画面，以同色系纵向底色补齐透明区，再等比缩为 1024 × 1024 的不透明方形背景。背景输入没有新加圆角遮罩，最终外形交给系统处理。玻璃材质是原图中已烘焙的画面；这不是重新绘制或拆分得到的鲸尾、海面多图层设计。

Tauri 将 Assets.car 放入 Contents/Resources，并通过 Info.plist 的 `CFBundleIconName=AppIcon` 加载；`CFBundleIconFile=icon.icns` 保留传统后备。当前系统与运行中应用读取的图标已核对一致，没有额外白色套底。

## 重新生成

在项目根目录执行：

```sh
python3 scripts/prepare-apple-icons.py
```

依赖本机 ImageMagick、iconutil 和 Xcode actool。脚本固定核对原图 SHA-256；原图变化时必须重新测量，不能直接套用本例的裁切坐标或连通区域编号。默认候选目录是 `target/apple-icon-sop/final/`，包含传统母版、明暗合成、各尺寸 PNG、ICNS、原生源文件和编译资源。

检查完整边框、真实 alpha、16/32/64/128 像素表现及系统加载结果后，才将相应资源接入项目。常规应用构建直接打包预编译的 Assets.car；更新原生图标时需重新运行资源编译。运行实例存在时采用独立输出目录验证，不能覆盖正在使用的应用包。

本轮资源编译、重封装、签名与实际启动证据见[验证记录](../../tasks/artifacts/integrate-whale-icon/evidence/验证记录.md)。系统对原路径短暂返回旧图标时，先确认包内资源一致，再仅更新时间并重新注册该应用包；没有清理全局图标缓存或重启 Dock/Finder。

## 来源

- 用户原始 PNG 与本地实测，2026-12-08。
- [Apple App icons HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons)，访问日期：2026-12-08；通过官方文档 JSON 核对正文。
- [Apple Design Resources](https://developer.apple.com/design/resources/)，访问日期：2026-12-08。
- 本机 Apple 图标操作规范；该用户级规范不随仓库分发。

## 分享封面与 README 展示

| 文件 | 用途 |
| --- | --- |
| [分享封面 PNG](social-preview.png) | 1280 × 640 像素，既有鲸尾图标、Beluga 名称与英文定位；无固定版本号，列出四种终端和 ad-hoc／未公证限制 |
| [可编辑 SVG](social-preview.svg) | 封面排版源文件，内嵌既有图标，避免外部图片依赖 |
| [设置页截图](../../docs/images/settings-general.png) | 2026-12-10 从实际运行的发行版 0.2.5 采集，含十语言选择和精简通用页；不作完整候选交互或 A → B 验收证明 |

封面仅组合已有图标、背景、文字与装饰线条，不使用 AI 重新生成品牌图形。SVG 内嵌图标，可在支持 SVG 的浏览器或设计工具中编辑与导出。当前 PNG 使用 Chromium 的 1280 × 640 Canvas 从 SVG 栅格化；中文采用本机字体。ImageMagick 的默认 SVG 渲染器在本机出现文字重叠和渐变丢失，不应用其未经检查的输出替换当前 PNG。

导出后已核对 1280 × 640 尺寸、字体、鲸尾图案、边距和缩略可读性。2026-12-10 已上传到 [SSBun/Beluga 的 Social preview](https://github.com/SSBun/Beluga/settings)，公开页面的 `og:image` 和 `twitter:image` 均指向 [GitHub 托管封面](https://repository-images.githubusercontent.com/1490833640/2dff40ee-78a6-4bde-9bf8-5b005ca6c59a)。已实际下载并查看返回图像：尺寸相同，SHA-256 与仓库 PNG 一致，为 `ccd7b1ed1500e7c9e0ae6df1be3b7a374f99fcc8ff8e870ca1fc7029c2dc4fd7`。第三方平台的预览缓存不在该配置验证范围内。

本轮用户明确要求完整 README SOP，十语言作为该交付范围的明确例外执行：根 README 为英语，其余九版在 docs/i18n，导航与正文事实同步。专题文档保持简体中文。

## 菜单栏模板图标

[菜单栏鲸尾](../../src-tauri/icons/menu-bar.png) 来自既有独立鲸尾的 alpha，不包含玻璃面板。导出为黑色前景、透明背景的 36×36 PNG，在当前 tray-icon 实现中显示为 18pt；32px 内容区居中保留 2px 外沿。Tauri 通过 `icon_as_template(true)` 交给 macOS 适配明暗着色。

可用现有 ImageMagick 重建：

```sh
magick src/assets/whale-mark.png -alpha extract -threshold 65% -morphology Open Disk:1 -morphology Close Disk:2 -trim +repage -resize 32x32 -gravity center -background black -extent 36x36 /tmp/beluga-menu-alpha.png
magick -size 36x36 xc:black /tmp/beluga-menu-alpha.png -alpha off -compose CopyOpacity -composite PNG32:src-tauri/icons/menu-bar.png
```

左键或右键点击图标均打开同一个无箭头 AppKit `NSPanel`；macOS 26 使用 `NSGlassEffectView` 的 Clear Glass 样式，旧系统回退到 `NSVisualEffectView` 模糊材质，React 层保持背景透明。面板左边缘对齐图标点击区域，顶部紧接菜单栏下方。菜单文字为13pt，图标和间距使用紧凑尺寸；新版本号显示在检查更新行的右侧，结果说明放在提示与无障碍公告中，不占用底部空间。应用图标与原始鲸尾文件不因模板导出而改变。

## 名称与兼容性

正式名称为 **Beluga（白鲸）**。应用包、应用标识、数据目录和终端集成统一使用 Beluga 命名。
