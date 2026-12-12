# About GitHub/Star 徽章验证

## 范围与来源

用户要求按About GitHub/Star推广SOP实施；已读取完整SOP和Seahorse参考图。只增加版本下方的紧凑徽章，复用原有About轴线、语言和错误反馈；不复制参考图标注框/卡片，不增加Star数量、令牌或自动加星。

origin为`https://github.com/SSBun/Beluga.git`，前后端目的地均为`https://github.com/SSBun/Beluga`。[HTTP检查](repository-url.txt)返回200。GitHub与星形来自官方Primer Octicons，MIT许可保留并随`dist/licenses/primer-octicons.txt`发布，已与源许可逐字比较相同。

## 参数

12px medium文字、14×14px GitHub标志、11×11px实心星形；两段图文间距6px/5px，内边距水平10px/垂直6px，共用6px外圆角、1px描边与单条1px接缝；右段12%中性次级底色。距版本约20px，普通约143×30px，24px字体时约198×46px。悬停只改背景，焦点为3px蓝色外框，增强对比度改用主前景描边。

## 原生观察

- [原生About截图](native-about.png)确认实际消费路径与图标模板色。第一次观察图标为方块，根因为SVG数据URL未加引号；已按现有ModernIcon方式修复并复查。
- [原生链接诊断](native-link-result.json)记录唯一AXLink、中文帮助、精确URL和成功调用状态。诊断期间临时将`native:opened`加入帮助文字以确认真实Tauri分支调用成功，随后移除，最终界面无诊断内容。
- 固定URL由主设置窗口专用命令异步交给系统默认浏览器，调用成功；系统默认浏览器为ego lite。不接受调用者传入URL，其他窗口由现有ensure_main校验拒绝。
- [原生最窄窗口](native-minimum.png)、[独立几何回读](native-minimum-frame.json)及[AX信息](native-minimum-ax.json)确认实际760×690窗口文字完整。检查后以独立回读确认恢复原940×690、x=810/y=210。

## 浏览器中的实际组件

[预览页](preview.html)加载真实App、LanguageProvider、GitHubStarLink与项目CSS，原生invoke为明确标记的模拟，不代表它运行了原生后端。

[交互观测](browser-interaction.json)确认：Tab从About导航进入唯一链接，focus-visible和3px焦点框可见；Enter、左段、右段各一次相同命令；只有一个a，没有可聚焦子控件，两个图标均aria-hidden。见[焦点截图](keyboard-focus.png)。

[布局矩阵](layout-matrix.json)及截图确认深浅色模拟背景、prefers-contrast:more、24px字体及200%缩放下主要文字完整，图标模板有效。见[浅色徽章](badge-light.png)与[增强对比度徽章](badge-contrast.png)。浏览器期望设置760px视口但实际观测仍为2022px，因此不使用场景名称中的minimum作为窄视口证据；最窄条件由上方真实原生窗口760px回读建立。

## 检查与限制

- `pnpm run check`、`pnpm run build`、`cargo check -p beluga`和`git diff --check`通过。
- 没有运行单元测试或项目测试套件，没有更改用户全局键盘/外观/权限设置，没有执行GitHub Star。
- 原生点击/固定URL命令和Native AX已实测；左右区域及Tab/Enter的分支一致性通过浏览器中的真实组件和模拟invoke观测，不冒充原生硬件键盘测试。网络页面的最终加载由默认浏览器负责，另有独立HTTP 200检查。
- 浅色与增强对比度是组件级模拟检查，不声称为整个应用新增了浅色主题。此任务不认证之前输入安全改动的R2验收。
- 开发实例因新增原生命令被已有Tauri开发流程重编译；没有主动启动第二个原生实例。窗口原几何已恢复，不关闭用户应用。
