# Beluga 文档

Beluga 是面向 macOS 本地 zsh 的终端上下文补全应用。项目首页为[英文 README](../README.md)，完整中文版见[简体中文 README](i18n/zh-CN/README.md)。两者与其余八语言版本使用相同安装步骤、命令、限制和发布事实。

| 需要做什么 | 阅读入口 |
| --- | --- |
| 下载应用并首次使用 | [下载与首次使用](i18n/zh-CN/README.md#下载与首次使用) |
| 安装依赖、源码启动、构建应用包 | [构建与贡献](i18n/zh-CN/README.md#构建与贡献) |
| 安装或移除终端支持，了解 `.zshenv` 的变更 | [终端集成](终端集成.md) |
| 找到备份、恢复启动文件 | [文件与恢复](终端集成.md#文件与恢复) |
| 处理辅助功能权限或重新构建后的授权 | [首次使用与授权](i18n/zh-CN/README.md#下载与首次使用) |
| 了解支持的终端、会话重连与交互限制 | [支持范围与验证](i18n/zh-CN/README.md#支持范围与验证) |
| 查找组件职责和功能验收状态 | [功能与验证](功能与验证.md) |
| 找到配置、历史、规格缓存和诊断命令 | [更新与常用命令](i18n/zh-CN/README.md#更新与常用命令) |
| 了解更新签名、发行及实际升级边界 | [自动更新](自动更新.md) |
| 维护鲸尾图标与分享封面 | [品牌素材](../assets/branding/README.md) |
| 检查许可与上游来源 | [文档与许可](i18n/zh-CN/README.md#文档与许可) |

## 应用标识

Bundle ID 为 `com.ssbun.beluga`，终端组件为 `beluga-term`，应用数据保存在 `~/Library/Application Support/Beluga`。

## 如何阅读验证记录

源码实现、类型检查、构建、签名验证、实际启动与完整终端交互是不同层次的证据。专题文档保留此前检查结果及日期，不表示每次文档修改都会重跑所有检查。0.2.5 的双架构 CI、发布和公开归档核对已完成，本轮也实际打开该发行版采集设置页截图；候选定位、选择、写回，A → B 升级和权限连续性仍需单独验收。

## 文档语言与发布状态

应用界面与 README 支持 English、简体中文、繁體中文、日本語、한국어、Deutsch、Français、Español、Português (Brasil)、Русский，十版 README 首屏可互相切换。专题指南当前仍为简体中文。

安装包见[最新 Release](https://github.com/SSBun/Beluga/releases/latest)。应用采用 ad-hoc 签名，未经 Apple 公证；首次打开和升级后权限限制见 README。分享封面已在 GitHub Social preview 配置，公开页面的 `og:image`、`twitter:image` 及其返回图片均已核对。
