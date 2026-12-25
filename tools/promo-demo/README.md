# PromoKit 双窗口采集原型

## v0.6 一键录制 Git 或 npm 补全

在 Beluga 仓库根目录运行以下命令。

```sh
tools/promo-demo/promo record git-completion
tools/promo-demo/promo record npm-completion
```

需要 macOS 15 或更高版本、Xcode、Python 3.10+、FFmpeg（含 ffprobe）、一个已开启 Remote Control 的本机 Rex 客户端及其 CLI。启动终端需要屏幕录制权限，Beluga 需要辅助功能权限。工具不会更改权限。首次使用请先运行 `cargo build -p beluga --bins`，并在另一终端从仓库根目录运行 `pnpm dev`。确保该开发服务器监听 1420 端口。录制使用现有调试二进制和当前开发服务器。

命令编译采集器，使用独立临时主目录启动 Beluga，创建带随机后缀的 Rex 演示会话及独立窗口。只向该会话的唯一窗格发送输入。两条命令可单独运行。Git 场景先输入 `git `，npm 场景先输入 `npm `。候选稳定后，分别追加 `co` 或 `in`，再依次发送 ↓、↑、Esc。全程不发送回车。窗口会切到前台，请勿切换、移动、调整大小或输入个人内容。需要中断时可从启动端发送 SIGINT 或 SIGTERM。

每次成功后，命令输出 `~/Movies/PromoKit/` 下的独立目录。`demo.mp4` 保留原始可变帧率，`completion.png` 是约第 2.9 秒的静态画面，`preview.jpg` 展示六个采样时刻，`report.json` 包含尺寸、帧率、时长、草稿和高亮位置检查结果。程序按每秒 10 帧识别默认 Classic 蓝色选中行，验证它下移、回到原位并消失，同时检查 Rex 中的 `git co` 或 `npm in` 草稿。保留每次输出的目录和报告，用于[批量合成讲解视频](VIDEO.md)。颜色检查无法识别候选文字，发布前需查看预览。

当前仅支持该固定场景。裁剪区域按默认 Rex 字号和演示提示符从面板位置偏移，大小为 960 × 540 点，2× 下输出 1080p。不同字号或侧栏布局可能影响画面。程序会轮询窗口身份、位置和焦点，检查间隔内的变化可能无法识别。窗口白名单无法隐藏同一窗口里的个人信息。若启动失败，请检查窗口标题、可用区域和权限。遇到窗口身份不符、时序超限或质量检查失败时，程序停止并丢弃临时素材。清理时若演示会话布局已改变，程序会保留该会话并报告 ID，避免关闭新增的窗格。

## v0.1 模拟窗口

在 macOS 15 及以上版本使用安装了 macOS 15 或更新 SDK 的 Xcode，从仓库根目录运行以下命令。启动程序的终端需要屏幕录制权限。程序只检查权限，不会自动申请。

```sh
out=$(mktemp -d)
swiftc -parse-as-library -O -target "$(uname -m)-apple-macos15.0" tools/promo-demo/Demo.swift -o "$out/demo" && "$out/demo"
```

演示会在主屏幕前方显示约 5 秒。窗口不接收鼠标和键盘，期间点击或输入仍会送给后方的应用。程序不会发送按键或执行命令。每次运行会在 `~/Movies/PromoKit/` 下创建一个独立目录，路径显示在终端。`completion.png` 是选中 `commit` 时的截图，`demo.mp4` 记录输入、候选切换和插入的模拟过程。

默认模式下，ScreenCaptureKit 仅采集当前进程中两个指定窗口，关闭光标、系统音频和麦克风。主屏可用区域足够时使用 1920 × 1080 点，较小屏幕按比例缩小，再按实际像素倍率输出。60 fps 是采集上限，录制为可变帧率。若要检查输出，可在生成目录中运行以下命令。

```sh
sips -g pixelWidth -g pixelHeight completion.png
ffprobe -v error -show_entries stream=codec_name,width,height,avg_frame_rate,nb_frames,duration demo.mp4
```

本机第二次实录的截图和视频均为 3840 × 2160，视频 5.15 秒、237 帧，平均约 46 fps。两次实录均未达到稳定 60 fps。

## v0.2 实录 Rex 与 Beluga

准备一个独立的 Rex 演示会话，标签为 `promokit-capture`，终端标签页为 `PromoKit`。本机 Rex 的窗口标题为 `PromoKit - promokit-capture`。使用独立的演示主目录启动 Beluga 及对应的 `beluga-term`，不要连接个人历史。将该终端显示在独立窗口中，输入 `git ` 让候选面板出现。通过另一个控制进程运行采集命令，保持 Rex 在前台。

```sh
"$out/demo" --list
# 以下 ID 和坐标仅为示例。请替换为本次演示窗口的实际值。
"$out/demo" --rex 56012 56016 71414 620 89 960 540
```

参数依次为 Rex 窗口 ID、浮动面板窗口 ID、Beluga 进程 ID、裁剪区左上角 X、Y、宽和高。坐标按 macOS 全局显示坐标系的点计算，主屏左上角为原点。宽高取正偶数。录制区需完全位于单个显示器和 Rex 窗口内，并包含整个面板。避开侧栏、标签和个人内容。以 2× Retina 为例，960 × 540 点输出 1920 × 1080 像素。

工具仅在开始时检查窗口身份、标题和范围。录制期间不要移动窗口、切换会话或输入敏感信息。窗口白名单不能隔离同一窗口内的标签页。`--list` 只显示匹配的演示终端与 Beluga 浮动面板元数据。工具不会自动启动应用或发送按键。可用 `rex send` 和 `rex send-key` 指定演示会话与窗格，依次输入 `c`、`o`，按下方向键、上方向键和 Esc。约第 2.9 秒截取静态图。

本机实录使用两个不同进程，PNG 和 H.264 视频均为 1920 × 1080。视频 5.7 秒、226 帧，平均约 39.65 fps。抽帧可见输入变化、候选和文档，末尾 Esc 关闭面板并保留 `git co`。本轮没有验证跨应用 4K、恒定 60 fps 或动态追踪。
