# Beluga 候选界面

`src/App.tsx` 渲染候选界面。`src/beluga/` 接收应用通信层的终端输入、按键和设置通知，`src/state/` 管理当前命令缓冲区与候选状态。解析器读取补全规格，`src/generators/` 计算动态候选，`src/suggestions/` 过滤和排序候选。

从仓库根目录构建并启动 Tauri 后，在终端新开会话来观察候选界面。完整命令见[项目 README](../../README.md#快速开始)。
