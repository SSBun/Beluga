<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>適用於 macOS 的終端機情境補全。</strong></p>
  <p>使用本機 zsh 時，在獨立候選面板查看指令、參數、路徑及歷史建議。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">下載安裝</a></strong> · <a href="../../终端集成.md">終端機指南</a> · <a href="https://github.com/SSBun/Beluga/issues">回報問題</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="README.md"><strong>繁體中文</strong></a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>應用程式介面與 README 支援十種語言；主題文件目前為簡體中文。</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Beluga 0.2.5 設定頁：語言選擇與補全控制">
</p>

*0.2.5 實際設定畫面，擷取於 2026-12-10。此圖不代表終端機寫回或 A → B 升級已驗收。*

## 下載與首次使用

前往[最新 Release](https://github.com/SSBun/Beluga/releases/latest)。**0.3.0**（macOS 組建編號 **8**）提供 `aarch64`（Apple Silicon）與 `x86_64`（Intel）ZIP 安裝包。解壓縮後將 `Beluga.app` 複製到 Applications。

**採用 ad-hoc 簽章，未經 Apple 公證**，不需要付費 Apple 開發者憑證。首次開啟時，可能需要在「系統設定 → 隱私權與安全性」中手動允許；更新後可能需要重新授予輔助使用權限。0.2.0 沒有更新公鑰或 endpoint，必須先手動安裝一次新版。

1. 開啟 Beluga，在「終端集成」頁為所用終端機選擇安裝支援。
2. 在權限頁開啟 macOS 輔助使用設定，由本人授權目前的應用程式。若有舊項目，使用在 Finder 中顯示來找到目前 App。
3. 在一般設定啟用自動補全，開啟新的本機 zsh 視窗或分頁並輸入指令，觀察候選。既有 Shell 不會自動重新連接。

安裝支援會備份並在 `~/.zshenv` 頂部加入 Beluga 管理區塊，並將啟動腳本寫入應用程式資料目錄；不會變更預設 Shell。移除最後一個終端機支援時只移除該區塊。復原及手動編輯保護請見[終端機指南](../../../docs/终端集成.md)。

## 核心功能

少記指令、少打路徑，讓終端機操作更順手。

- **邊輸入，邊找指令**：輸入時就能看到指令與選項建議。
- **看懂再選**：在候選面板查看指令與選項的簡短說明。
- **長路徑，不必打全**：從候選清單選擇符合的檔案與資料夾，省下逐字輸入的操作。
- **繼續用熟悉的終端機**：支援 Terminal.app、iTerm2、Ghostty 與 Rex 的本機 zsh 工作階段。
- **依習慣調整**：選擇 Classic 或 Modern 樣式，使用十種介面語言之一，隨時從選單列開關補全。

[下載 Beluga](https://github.com/SSBun/Beluga/releases/latest)，在下一個終端機工作階段試試。

## 更新與常用指令

選單列或關於頁的檢查更新會開啟 Tauri 更新視窗。說明為純文字，下載支援進度、取消及重試；驗證簽章後，仍須由使用者選擇重新啟動並更新。自動檢查預設在啟動約 30 秒後及每 24 小時執行，可以停用；背景錯誤或沒有更新時不彈出視窗。網路與清單錯誤會明確顯示，不會誤報為最新版本。

固定的[更新清單](https://github.com/SSBun/Beluga/releases/latest/download/latest.json)及已提交公鑰驗證更新封存檔與簽章版本，這與 Apple 公證不同。重新啟動會中斷補全，之後需要新開終端機工作階段。詳見[更新與發行](../../../docs/自动更新.md)。

在終端機整合頁安裝 `beluga` 指令，再開啟新的 zsh 工作階段：

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` 檢查本機服務；`doctor` 檢查 helper、Shell 啟動入口與輔助使用狀態。`doctor --fix` 先備份確認為應用程式產生的腳本，再修復舊 App 路徑；其他問題需手動處理。指令安裝於 `~/.local/bin/beluga`，該目錄會加入 zsh `PATH`。成功回傳 0，出現問題回傳 1。輸出為英文；重新導向或設定 `NO_COLOR` 時不顯示色彩。

| 本機資料 | 路徑 |
| --- | --- |
| 設定 | `~/Library/Application Support/Beluga/settings.json` |
| 執行狀態 | `~/Library/Application Support/Beluga/state.json` |
| 應用程式指令歷史 | `~/Library/Application Support/Beluga/history.sqlite` |
| 補全規格 | 內建於 Beluga，隨應用程式版本更新 |

Bundle ID 為 `com.ssbun.beluga`，終端機元件為 `beluga-term`。

## 支援範圍與驗證

設定與應用程式工作階段歷史保存在本機。[Fig 補全規格](../../../public/licenses/fig-autocomplete.txt) 首次使用即可離線載入。動態建議可能呼叫需要連網的本機工具。請只使用可信的自訂規格。

專案仍在開發，原生整合適用於 macOS、本機 zsh 與上述四種終端機；最低 macOS 版本尚未獨立驗證。Rex 僅支援執行 Beluga 的本機工作階段。SSH、tmux、screen、其他 Shell、Linux 與 Windows 不在此原生入口範圍內。AI 聊天、AWS 帳號登入、遙測及舊 InputMethodKit 擴充尚未遷入此應用程式。

缺少輔助使用權限、焦點不明確、指令正在執行或位置不可用時，會限制候選顯示與寫回。已安裝或已連接不能證明每個終端機的定位、選取與插入都已通過驗收。

[0.2.5 CI](https://github.com/SSBun/Beluga/actions/runs/48502918542) 與[發行流程](https://github.com/SSBun/Beluga/actions/runs/48502926904) 兩架構首次執行均成功。公開封存檔、摘要、更新簽章、包內版本與架構均已核對；本輪也實際開啟 0.2.5 設定頁擷取畫面。完整候選互動、A → B 安裝重新啟動、設定保留及輔助使用權限延續仍未驗證。本次文件變更不執行單元測試或專案測試套件。請見[功能證據](../../../docs/功能与验证.md)、[終端機驗證](../../../docs/终端集成.md)與[發行邊界](../../../docs/自动更新.md)。

## 建置與貢獻

建置需要 macOS、Node.js 22、pnpm `9.11.0`、Rust `1.91` 或更新版本、Xcode Command Line Tools 與網路。一般建置使用已提交的圖示資源；重新產生圖示另需 Xcode `actool`，請見[品牌流程](../../../assets/branding/README.md)。

在儲存庫根目錄執行：

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` 建置工作區相依項目與前端；原生開發前先建置 `beluga-term`。僅執行 `pnpm dev` 只啟動前端。本機 debug 打包：

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

helper 放在 `Contents/Resources/bin/`。本機預設使用 ad-hoc 簽章，可用 `BELUGA_SIGNING_IDENTITY` 選擇既有個人憑證，但不會因此完成公證或發布。`pnpm check` 檢查 TypeScript；`pnpm build` 不能取代原生建置或互動驗證。原始碼推送執行 CI，新版本標籤通過版本及 CHANGELOG 核對後自動發行。

透過 [GitHub Issues](https://github.com/SSBun/Beluga/issues) 提供應用程式、macOS、終端機版本，簽章與權限狀態、重現步驟及預期與實際結果。請先移除私人路徑、帳號、金鑰與指令歷史；貢獻時保留上游著作權聲明。

## 文件與授權

- [文件導航](../../../docs/README.md)：設定、疑難排解及開發。
- [終端機整合](../../../docs/终端集成.md)：連接、復原與驗證。
- [功能與架構](../../../docs/功能与验证.md)：實作範圍及證據。
- [自動更新](../../../docs/自动更新.md)、[CHANGELOG](../../../CHANGELOG.md)、[品牌來源](../../../assets/branding/README.md)。

引擎來自 [Amazon Q Developer CLI v1.6.0，提交 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)。保留 [MIT](../../../LICENSE.MIT)、[Apache-2.0](../../../LICENSE.APACHE) 與原著作權聲明，各元件依對應條款使用；`alacritty_terminal` 保留 Apache-2.0。Beluga 不使用 AWS 品牌。使用者提供的鯨尾圖案沒有另行授予散布或商標權，程式碼授權不等於額外品牌授權。[分享封面](../../../assets/branding/social-preview.png)另有[可編輯 SVG](../../../assets/branding/social-preview.svg)。
