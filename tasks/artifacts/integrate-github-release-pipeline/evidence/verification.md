# GitHub CI/CD 实际验证

## 当前分发方式

用户明确接受免费分发：应用为 ad-hoc 签名、未经 Apple 公证；保留现有 Tauri 更新密钥、完整签名和版本绑定。首次打开与辅助功能权限限制写入 README、更新说明和 Release 标题。Apple 凭据不再是当前发行的前置条件。

`0.2.5` 已作为 latest 公开，完整 CI／Release 均在 run attempt 1 成功。双架构全部公开下载与固定 endpoint 已独立核对；`0.2.4` 保留，既有标签和资产均未覆盖。

## 已推送与验证的版本

| 版本 | 源码提交 | 结果 |
| --- | --- | --- |
| 0.2.1 | a6d22b7950fd20434861dea72d313da6ec4c2c1e | 首次流水线；CI 发现工作区输出依赖顺序缺陷。 |
| 0.2.2 | dc84c661324cfc19943367917360ef67efaf6d36 | 双架构 CI 通过；当时采用 Developer ID／公证方案，缺 Apple 凭据时正确阻止发行。 |
| 0.2.3 | 8f962bc9999720ddffeaa119ebe04bb3503c2134 | 改用 ad-hoc；双架构 CI 通过，ARM release 和本地完整归档通过；草稿按标签查询缺陷复现后取消发行，空草稿清理。 |
| 0.2.4 | d5ecdb64d99047ac172ff715bb788a20f763e229 | 双架构 CI／release 构建通过；发布 job 第二次尝试成功，11 个资产公开。 |
| 0.2.5 | 17d7d9b3c21e31d179ce0d8c00e01ec7d87afc31 | 双架构 CI 和完整 Release 首次运行成功；直接使用创建响应 ID，无手动草稿或重跑。 |

既有标签全部保留，不移动、覆盖或重签已公开版本。

## 0.2.5 的首次完整发行

- [CI 48502918542](https://github.com/SSBun/Beluga/actions/runs/48502918542)：两架构均 success，run attempt 1。
- [Release 48502926904](https://github.com/SSBun/Beluga/actions/runs/48502926904)：前置检查、两架构 release 构建、远端标签核对、首次创建草稿、上传、草稿下载验签、公开及固定 endpoint 核对均 success，run attempt 1。
- [公开版本 v0.2.5](https://github.com/SSBun/Beluga/releases/tag/v0.2.5)：11 个上传资产。GitHub 页面显示 13 项，因为另有 2 个自动生成的源码归档。
- 主 Agent 再次独立下载原 CI 产物，检查源码提交、版本、构建号、摘要、完整签名及合并清单；随后无认证下载 11 个公开文件，逐项与原 CI metadata 匹配。
- 两种架构 ZIP 和更新归档分别解包，实际 App 版本 0.2.5、构建号 7、标识 com.ssbun.beluga、main／两份 helper 的 CPU 架构和 ad-hoc 签名全部符合预期。
- 固定 endpoint 原始字节与合并清单一致，版本 0.2.5、两平台完整，distribution 明确 ad-hoc／未公证；完整更新签名绑定 0.2.5。
- 已登录 SSBun 的浏览器页面显示 Latest、正确标签／源码提交、分发警告和全部上传资产，保存截图后关闭任务空间。
- 没有建立或运行真实 PR；仅从 YAML 静态确认 pull_request 与 main 推送共享同一构建 job，并且没有发行 Secrets。

证据：[CI](ci-0.2.5.json)、[Release](release-0.2.5.json)、[公开资产](release-0.2.5-assets.json)、[ARM 元数据](ci-0.2.5-aarch64-build-info.json)、[Intel 元数据](ci-0.2.5-x86_64-build-info.json)、[公开下载和 App 核对](public-0.2.5-verification.json)、[当前清单](public-0.2.5-latest.json)、[GitHub 页面](github-release-0.2.5.jpg)。

## 0.2.4 的真实公开发布

- [CI 48496888182](https://github.com/SSBun/Beluga/actions/runs/48496888182)：Apple Silicon 和 Intel 均 success。
- [Release 48496895272](https://github.com/SSBun/Beluga/actions/runs/48496895272)：两架构构建成功；attempt 1 创建草稿后立即列表查询未获得预期状态，未上传或公开不完整资产；仅重跑失败的发布 job，attempt 2 success。
- [公开版本 v0.2.4](https://github.com/SSBun/Beluga/releases/tag/v0.2.4)：双架构 ZIP、更新 tar.gz、更新签名、各归档 SHA-256，以及统一 latest.json，共 11 个文件。
- 已独立无认证下载全部公开文件，完整更新签名、版本绑定和 SHA-256 均通过。
- 对两种架构的 ZIP 和更新 tar.gz 分别解包，检查 CF 版本 0.2.4、构建号 6、标识 com.ssbun.beluga、main／两份 helper 的 ad-hoc 签名和 CPU 架构，均通过。
- 公开文件逐个与 GitHub 原构建 build-info 的长度和 SHA-256 比对，11 个文件及合并清单一致。
- 固定 endpoint 的原始字节与合并清单一致，平台为 darwin-aarch64、darwin-x86_64；distribution 明确 codeSigning=ad-hoc、notarized=false，说明含分发限制。

证据：[CI](ci-0.2.4.json)、[Release](release-0.2.4.json)、[ARM 元数据](ci-0.2.4-aarch64-build-info.json)、[Intel 元数据](ci-0.2.4-x86_64-build-info.json)、[公开下载与 App 核对](public-0.2.4-verification.json)、[公开清单](public-0.2.4-latest.json)。

## 草稿复制延迟修复

GitHub release 列表存在复制延迟，不能把创建后列表暂时缺失视为草稿不存在。与本次观察相符的官方说明见 [cli/cli#6599](https://github.com/cli/cli/issues/6599)。

修正后由创建 API 直接返回 draft 对象与 ID，后续按 ID 检查资产及公开状态；列表只用于恢复既有版本。创建前核对远端 peeled tag 指向构建源码提交。

已在既有 0.2.3 标签上验证相同 POST 参数：立即返回有效草稿 ID，立即按 ID 读取成功，再删除本次空私有草稿，确认既有 latest 0.2.4 未受影响。证据见 [draft-post-response.json](draft-post-response.json)。该单项 API 检查随后由 0.2.5 的首次完整 GitHub 运行验证补充，没有将重跑成功冒充首次路径通过。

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
