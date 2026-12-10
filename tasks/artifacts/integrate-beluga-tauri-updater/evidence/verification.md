# 更新器接入自检证据

## 已观察结果

| 检查 | 结果与边界 |
| --- | --- |
| `pnpm check` | 通过，检查实际 React 接入和十种语言文案的 TypeScript 类型 |
| `cargo check -p beluga --locked` | 最终源码通过；官方 updater 固定为 2.14.1，当前 Rust 为 1.91 |
| `pnpm exec tsc --noEmit --module NodeNext --moduleResolution NodeNext --target ES2022 --types node --skipLibCheck scripts/build-update.ts` | 发行脚本类型检查通过 |
| `pnpm exec tsx scripts/build-update.ts --help` | 正常显示前置配置及 Apple 上传边界 |
| 无配置调用 `scripts/build-update.ts` | 在缺少 BELUGA_UPDATE_ENDPOINT 时停止，未构建正式更新、上传或生成清单 |
| `pnpm build` | 工作区及前端构建通过；保留既有 Browserslist 过期和候选包体积提示，未扩大范围处理 |
| 最终 `pnpm build:app` | 通过，生成 `target/debug/bundle/macos/Beluga.app`，约 62.67 MiB |
| `codesign --verify --deep --strict` | 最终开发 App 通过；已有本地脚本同时验证 helper，签名为 ad-hoc |
| 包内容 | bundle ID 为 com.ssbun.beluga，版本 0.1.0；主程序与 Resources/bin/beluga-term 均为 arm64 |
| `git diff --check` | 通过 |

## 前端浏览器观察

使用实际 Vite 页面 `?updater=1` 与临时模拟 IPC，不向产品代码加入演示开关或模拟数据。模拟只证明面板消费状态与发出命令的行为，不证明 Rust、真实服务器、验签或安装已运行。

- 发现更新、下载中、准备重启、已是最新、错误及未配置状态均能显示。
- 点击下载发出 download_app_update；下载中取消按钮可用并发出 cancel_app_update。
- 下载错误重试重新发起下载；安装错误保留重试与重启影响说明。
- 点击重启发出 install_app_update，面板转入安装中；没有执行真实安装或重启。
- 已知总大小显示百分比；未知总大小使用不定进度。
- 自动检查复选框发出偏好命令并消费返回状态；实际磁盘持久化尚未运行验证。
- 更新说明包含 HTML 标签时按字面呈现，说明区没有生成图片节点。
- 在 420×420 最小窗口和俄文较长文案下无横向溢出；长说明在内容区滚动，操作区保持可见。

截图：[正常面板](panel-available.png)、[最小窗口俄文面板](panel-small-ru.png)。版本与说明均为模拟数据。

## 尚未验证

- 新原生 App 的实际启动、菜单操作、窗口生命周期和设置落盘。已有旧进程保持运行，未将其重启以避免打断终端代理连接。
- 配置真实 HTTPS 服务后的版本检查、下载、官方签名验证、取消请求、应用替换和重启。
- Developer ID、公证、正式发行脚本全链路及真实 A → B 升级。
- 独立 Reviewer 复核：当前工具集没有可用的新鲜只读 Reviewer 启动工具。
- 未运行单元测试或项目测试套件，未执行远端发布。

发行环境检查仅记录变量是否存在：endpoint、公钥、私钥和 Apple 签名身份变量均未配置。钥匙串中 Developer ID Application 身份数为 0；未输出任何私钥或密码。
