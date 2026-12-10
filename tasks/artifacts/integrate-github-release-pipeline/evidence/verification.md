# GitHub CI/CD 实际验证

## 当前分发方式

用户明确接受免费分发：应用为 ad-hoc 签名、未经 Apple 公证；保留现有 Tauri 更新密钥、完整签名和版本绑定。首次打开与辅助功能权限限制写入 README、更新说明和 Release 标题。Apple 凭据不再是当前发行的前置条件。

`0.2.4` 已公开，双架构全部公开下载与固定 endpoint 已独立核对。`0.2.5` 修正首次创建草稿的复制延迟窗口，当前尚待新的完整 GitHub 运行。

## 已推送与验证的版本

| 版本 | 源码提交 | 结果 |
| --- | --- | --- |
| 0.2.1 | a6d22b7950fd20434861dea72d313da6ec4c2c1e | 首次流水线；CI 发现工作区输出依赖顺序缺陷。 |
| 0.2.2 | dc84c661324cfc19943367917360ef67efaf6d36 | 双架构 CI 通过；当时采用 Developer ID／公证方案，缺 Apple 凭据时正确阻止发行。 |
| 0.2.3 | 8f962bc9999720ddffeaa119ebe04bb3503c2134 | 改用 ad-hoc；双架构 CI 通过，ARM release 和本地完整归档通过；草稿按标签查询缺陷复现后取消发行，空草稿清理。 |
| 0.2.4 | d5ecdb64d99047ac172ff715bb788a20f763e229 | 双架构 CI／release 构建通过；发布 job 第二次尝试成功，11 个资产公开。 |

既有标签全部保留，不移动、覆盖或重签已公开版本。

## 0.2.4 的真实公开发布

- [CI 48496888182](https://github.com/SSBun/Beluga/actions/runs/48496888182)：Apple Silicon 和 Intel 均 success。
- [Release 48496895272](https://github.com/SSBun/Beluga/actions/runs/48496895272)：两架构构建成功；attempt 1 创建草稿后立即列表查询未获得预期状态，未上传或公开不完整资产；仅重跑失败的发布 job，attempt 2 success。
- [公开版本 v0.2.4](https://github.com/SSBun/Beluga/releases/tag/v0.2.4)：双架构 ZIP、更新 tar.gz、更新签名、各归档 SHA-256，以及统一 latest.json，共 11 个文件。
- 已独立无认证下载全部公开文件，完整更新签名、版本绑定和 SHA-256 均通过。
- 对两种架构的 ZIP 和更新 tar.gz 分别解包，检查 CF 版本 0.2.4、构建号 6、标识 com.ssbun.beluga、main／两份 helper 的 ad-hoc 签名和 CPU 架构，均通过。
- 公开文件逐个与 GitHub 原构建 build-info 的长度和 SHA-256 比对，11 个文件及合并清单一致。
- 固定 endpoint 的原始字节与合并清单一致，平台为 darwin-aarch64、darwin-x86_64；distribution 明确 codeSigning=ad-hoc、notarized=false，说明含分发限制。

证据：[CI](ci-0.2.4.json)、[Release](release-0.2.4.json)、[ARM 元数据](ci-0.2.4-aarch64-build-info.json)、[Intel 元数据](ci-0.2.4-x86_64-build-info.json)、[公开下载与 App 核对](public-0.2.4-verification.json)、[公开清单](public-0.2.4-latest.json)。

## 0.2.5 修正与验证前提

GitHub release 列表存在复制延迟，不能把创建后列表暂时缺失视为草稿不存在。与本次观察相符的官方说明见 [cli/cli#6599](https://github.com/cli/cli/issues/6599)。

修正后由创建 API 直接返回 draft 对象与 ID，后续按 ID 检查资产及公开状态；列表只用于恢复既有版本。创建前核对远端 peeled tag 指向构建源码提交。

已在既有 0.2.3 标签上验证相同 POST 参数：立即返回有效草稿 ID，立即按 ID 读取成功，再删除本次空私有草稿，确认既有 latest 0.2.4 未受影响。证据见 [draft-post-response.json](draft-post-response.json)。该检查不代替新的完整 GitHub 标签运行。

## 保护路径与本地检查

- actionlint、Node 语法、TypeScript、发行脚本类型、Rust verifier 和版本配置检查通过。
- 移除所有 Apple 环境变量，仅提供现有 Tauri 私钥时 preflight 通过；缺 Tauri 私钥仍拒绝，未输出密钥。
- 构建子进程过滤 APPLE_*，显式 --adhoc；不导入证书、不提交公证、不声称 Gatekeeper 信任通过。
- 错误分发元数据在上传前拒绝；完整签名工具接受合法包，拒绝错误版本和被篡改字节。
- 本地 0.2.3 与 0.2.4 的真实 release App、ZIP 和签名更新包均通过检查，使用同一生产更新密钥，没有更换公钥。
- 私钥仅保存在仓库外受限目录和 GitHub Secret；未记录 GitHub Secret 原值。
- 未运行单元测试或项目测试套件。

## 保留的验收边界

签名完整性与 Tauri 更新真实性均不等于 Apple 公证。当前版本始终为 ad-hoc／未公证，不需要新增 Apple Secrets 或 Variables。

没有安装或重启用户正在运行的应用；真实客户端 A → B 升级、设置保留、辅助功能权限连续性和新终端接入仍未验证。0.2.0 没有更新公钥和 endpoint，需要手动安装一次新版。

当前会话没有可用的新鲜独立 Reviewer 工具。独立复核义务保持 Required，不以自审、构建或公开下载成功代替。
