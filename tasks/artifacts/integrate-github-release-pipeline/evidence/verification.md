# GitHub CI/CD 实际验证

## 已推送版本

- `v0.2.1`：提交 `a6d22b7950fd20434861dea72d313da6ec4c2c1e`，首次接入流水线。
- `v0.2.2`：提交 `dc84c661324cfc19943367917360ef67efaf6d36`，修复全新 runner 的工作区输出依赖顺序。
- 原有 `v0.2.0` 未移动。

这些是源码验证标签；当前没有公开 GitHub Release 或安装包。

## 本地检查

- actionlint 1.7.12 检查两份 workflow 通过；下载的官方 actionlint 归档已核对其公开 SHA-256。
- Node 语法、TypeScript、发行脚本类型、Rust locked 和版本配置检查通过。
- 使用一次性临时密钥与 Tauri signer 生成实际签名，验证工具接受合法归档，拒绝版本不匹配和被篡改字节。没有使用正式更新私钥签署这些验证数据。
- 只提交公钥；私钥通过标准输入保存至 GitHub Secret，并保留在仓库外的受限目录。没有读取或记录 GitHub Secret 原值。
- 未运行项目单元测试或测试套件。

## 真实 GitHub 运行

| 运行 | 结果 | 观察 |
| --- | --- | --- |
| [0.2.1 CI](https://github.com/SSBun/Beluga/actions/runs/48487201670) | 失败 | 两种架构均在 pnpm check 找不到 proto、解析器和 API 绑定输出。根因为新 runner 没有先构建工作区依赖。 |
| [0.2.2 CI](https://github.com/SSBun/Beluga/actions/runs/48487946083) | 成功 | 两个全新 macOS runner 先构建工作区依赖后，版本／类型、实际 App 构建及包内版本、CPU 架构、严格本地签名核对均通过。总耗时约 12 分钟。 |
| [0.2.2 Release](https://github.com/SSBun/Beluga/actions/runs/48487993019) | 前置检查失败，后续跳过 | 标签和版本／构建号检查通过；明确缺少 Apple 证书、证书密码、签名身份及完整公证凭据。没有创建不完整 Release。 |

成功 CI 的 API 记录见 [ci-0.2.2.json](ci-0.2.2.json)。Release 记录见 [release-0.2.2.json](release-0.2.2.json)。通过已登录的 GitHub 网页再次核对 CI Summary，状态为 Success、2 jobs completed；核对结束后关闭本次浏览器任务。

GitHub 账号通过 API 确认为 SSBun，Actions enabled；Secret 名单当前只有 TAURI_SIGNING_PRIVATE_KEY，Variables 为空。gh release list 读回为空。

## 未完成条件

要继续正式发行，需要配置：

- Secrets：`APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD`。
- Variable：`APPLE_SIGNING_IDENTITY`，必须为 Developer ID Application。
- 一套公证 Secrets：`APPLE_ID`／`APPLE_PASSWORD`／`APPLE_TEAM_ID`，或 `APPLE_API_KEY`／`APPLE_API_ISSUER`／`APPLE_API_KEY_CONTENT`。

未执行正式签名、公证、ZIP／更新包正向发布、draft 远端下载验签、公开 latest 清单核对及真实客户端 A → B 升级。相关流程代码已经提交，但目前只验证了缺凭据时拒绝发行的保护路径，不能声称完整发布链路通过。

当前会话没有可用的新鲜独立 Reviewer 工具，独立复核义务保持 Required，未以自审或 CI 成功代替。
