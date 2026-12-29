<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Beluga 白鯨圖示">
  <h1>Beluga</h1>
  <p><strong>少打字，少記指令，專心做手上的事。</strong><br>為 Mac 上的 Zsh 提供 IDE 式自動補全。<br>在熟悉的終端機選擇 Git 分支、查看選項說明，或找回上週建置成功的指令。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>下載 macOS 版 · v1.1.1</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip"><strong>Intel</strong></a> · <a href="#第一次補全">快速上手</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="README.md"><strong>繁體中文</strong></a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Beluga 顯示 Git 指令、本機分支、pnpm 指令碼與選項說明"></a><br><sub>Beluga 顯示 Git 指令、本機分支、pnpm 指令碼與選項說明 · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Beluga 能幫你省下哪些操作？

| 想做什麼 | 試試看 |
| --- | --- |
| 找一個記不全的選項 | 輸入 `git status --`，邊選邊看說明 |
| 切回某個分支 | 輸入 `git switch `，從目前倉庫的本機分支裡選 |
| 執行專案指令碼 | 輸入 `pnpm run `，檢視專案 `package.json` 中的指令碼 |
| 進入很深的目錄 | 輸入 `cd `，逐層選取目錄，用 Tab 補齊 |
| 找回上週執行過的指令 | 按 `Ctrl+R`，按專案、日期或執行結果篩選 |
| 接著做下一步 | 如果你常在 `git add` 後執行 `git commit`，Beluga 可以根據本機歷史記錄提出建議，由你決定何時執行。 |

## 第一次補全

Beluga 是一個 macOS 選單列應用。在 **Terminal.app、iTerm2、Ghostty、Kaku 和 Rex** 裡開啟 Zsh，就能在游標旁看到補全建議。你可以繼續使用自己的提示符、配色和終端機佈局。

**下載 macOS 版** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip) · [其他版本](https://github.com/SSBun/Beluga/releases/latest)

> **安裝前請留意**　此版本採用臨時簽名，尚未通過 Apple 公證。首次開啟時，macOS 可能要求你在「隱私與安全性」中手動允許。安裝終端機支援會先備份已有的 `~/.zshenv`，再新增一段由 Beluga 管理的啟動設定。預設 Shell 保持不變。

1. 解壓，把 `Beluga.app` 拖到「應用程式」並開啟。
2. 在「終端機整合」中找到你使用的終端機，點選「安裝支援」。
3. 從「權限」開啟 macOS 輔助功能設定，授權目前的 Beluga。回到「一般」，確認「自動補全」已開啟。
4. 新開一個 Zsh 分頁，輸入 `git sta`。選取 `status`，按 Tab。看到命令列變成 `git status`，就可以開始用了。

<details>
<summary>沒有出現候選，或想撤銷終端機整合？</summary>

先確認 Beluga 正在執行，目前視窗使用的是受支援的終端機和 Zsh。若更新後面板消失，檢查「輔助功能」中授權的是否是目前安裝的應用。

如果已在「終端機整合」裡安裝命令列工具，可在新分頁執行 `beluga doctor` 檢查服務、啟動指令碼和權限。移除最後一個終端機的整合時，Beluga 會移除自己管理的設定塊。手動修改過啟動檔案時，請先看[恢復說明](../../终端集成.md)。

</details>

### 終端機與相容性

未儲存模式時，新的 Zsh 工作階段預設使用實驗性 ZLE，由 Zsh 直接啟動外部指令。若面板未出現或與外掛衝突，可在「終端機整合」中切換至 PTY，再開啟新分頁。

## 使用指南與快速鍵

<details>
<summary><strong>在命令列裡查用法</strong></summary>

## 在命令列裡查用法

選取一個指令，就能在候選旁檢視用法。你可以在「一般 → 指令文件預覽」裡開關這項功能。遇到不熟悉的參數，可以先讀本機 `man` 手冊摘錄，再從 [tldr-pages 範例](../../内置命令示例.md)裡複製一個指令，按自己的需要修改。文件內容取決於指令和本機可用的手冊。

常用的 [Fig 補全規格](../../内置补全规格.md)和範例隨應用提供。第一次使用也能離線檢視內建內容。動態建議可能呼叫本機會聯網的工具。

### 讓建議跟著專案走

同樣輸入 `git `，Beluga 可以優先顯示你在目前目錄用過的指令。輸入 `git add ` 時，還能看到工作區內的檔案建議。換到另一個專案，指令面板會根據附近的 `package.json` 和鎖檔案列出相應的 npm、pnpm 或 Yarn 指令碼。

在「一般」裡選擇 Classic 或 Modern，隨時切換十種介面語言。暫時不需要建議時，可直接從選單列關閉補全。

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">觀看 npm 自動補全示範（11 秒，1080p）</a></p>

</details>

<details>
<summary><strong>智慧歷史與下一個指令 · 把長指令存成可編輯的片段</strong></summary>

## 從上次停下的地方繼續

### 智慧歷史與下一個指令

只記得上週有一個建置指令成功了？按 `Ctrl+R`，把範圍切到「目前專案」，再選「近 7 天」和「成功」。按 `Ctrl+F` 收藏選取的指令，或按 `Ctrl+T` 把它整理成片段。

如果你經常在 `git add` 後執行 `git commit`，Beluga 可以根據本機歷史、專案和上一個指令的結果預測下一步。接受預測只會填入指令。你可以單獨重置預測，保留指令歷史。

### 指令面板與快速鍵

| 預設按鍵 | 在本機 Zsh 中的作用 |
| --- | --- |
| `Ctrl+G` | 開啟指令面板，搜尋歷史、收藏、預測、專案指令碼、片段和已登記的 CLI |
| `F2` | 在指令面板中切換候選來源 |
| `Enter` / `Esc` | 在面板中填入選取項，或退出並恢復原來的草稿和游標 |
| `Ctrl+R` | 開啟歷史搜尋 |
| `Ctrl+X`，再按 `n` | 接受下一個指令預測 |

在「快速鍵」裡可以錄製、停用或重置面板、歷史搜尋和接受預測的按鍵。新開終端機工作階段後生效。已有的自訂 Zsh 繫結優先。

### 把長指令存成可編輯的片段

在「指令片段」中新建一個片段，觸發詞用 `glog`，範本填入下面這行。

```text
git log --author="${1:名字}" --since="${2:1 week ago}" --oneline${0}
```

在終端機輸入 `glog` 並接受片段，就可以直接改作者。按 Tab 跳到時間範圍，按 Shift+Tab 返回。`${0}` 指定最後的游標位置。片段支援 JSON 匯入和匯出，也可以限定在某個專案及其子目錄裡使用。

</details>

<details>
<summary><strong>遠端補全 (實驗性功能)</strong></summary>

## 遠端補全

在「終端機整合」安裝 `beluga` 命令列工具，新開分頁，在「SSH 遠端補全」確認已開啟面板，然後連線可信的 Linux 主機。

```sh
beluga ssh user@host
```

輸入 `docker lo`，從候選裡選 `logs`。如果想列出所有容器，輸入 `docker container ls --al` 就能看到 `--all` 的含義。

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![遠端補全列出 load、login、logout 和 logs](../../images/docker.png) | ![遠端補全顯示 --all，用於列出所有容器](../../images/nested2.png) |

**實驗性功能**　指令和選項來自內建規格，檔案和目錄由遠端 Zsh 查詢。靜態建議不代表遠端已裝有對應工具。目前支援單層連線，需要遠端允許 SSH Unix 套接字轉發。無需常駐服務，普通 `ssh` 的行為保持不變。[檢視連線要求與授權範圍](../../终端集成.md#ssh-远程补全原型)

遠端用 `Ctrl+N` / `Ctrl+P` 選擇，Tab 插入，`Ctrl+G` 關閉面板。遠端快速鍵受現有 Zsh 繫結影響。關閉 SSH 開關隻影響新連線。

</details>

<details>
<summary><strong>自訂補全 · 給團隊工具加補全</strong></summary>

## 自訂補全

### 用視覺化編輯器或 JSON 定義規則

假設團隊用 `mycli deploy --env` 選擇部署環境。把下面的規則儲存成 JSON 檔案，在「補全擴充功能」中匯入、檢查並啟用。輸入 `mycli deploy --env pr` 時，候選裡就會出現 `production`。

```json
{
  "name": "mycli",
  "subcommands": [{
    "name": "deploy",
    "options": [{
      "name": "--env",
      "suggestions": ["development", "staging", "production"]
    }]
  }]
}
```

匯入的規則預設關閉。規則不能執行任意指令碼，列舉目錄需要單獨授權。你也可以從[社群規則範例](../../../extensions/README.md)開始。

### 讓現有工具提供參數說明

- **讀取本機幫助**　在「補全擴充功能 → 可信任的命令列工具」填寫程式的絕對路徑。點選讀取或重新整理時，Beluga 會以目前使用者權限執行該程式的 `--help`。平時補全使用已儲存的結果。只新增你信任的程式。
- **用 AI 起草規則**　點選擴充功能頁的問號，複製生成提示詞。你可以把脫敏後的幫助文本交給自己選擇的助手，再檢查並匯入它生成的 JSON。Beluga 不會自動上傳這些內容。
- **在 SSH 中使用**　預設不共享自訂規則。若要讓這次連線查詢 `mycli` 的全域靜態候選，先啟用該全域規則，再執行 `beluga ssh --extension mycli user@host`。專案規則和本機目錄權限不會隨連線共享。

<p align="center"><img src="../../images/custom.png" width="360" alt="SSH 工作階段中 mycli 的環境參數補全為 production"></p>

</details>

<details>
<summary><strong>在多臺 Mac 間同步</strong></summary>

## 在多臺 Mac 間同步

在「同步」中選擇由雲端硬碟管理的資料夾。第一臺 Mac 建立同步目錄，另一臺加入。預設使用加密格式，請把恢復金鑰單獨存放在密碼管理器裡。檔案由你已有的雲端硬碟工具傳輸。

- 可同步介面語言、補全樣式、文件開關和快速鍵。全域片段和全域擴充功能需要單獨選擇。
- 可以立即同步，也可以每 30 秒檢查一次目錄。發生衝突時，選擇要保留的版本。
- 指令歷史、專案作用域和可信 CLI 授權留在本機。明文 JSON 僅適合可信私有目錄，有讀取權限的人能看到內容，有寫入權限的人能更改內容。

同步預設關閉。跨兩臺實體 Mac 的雲端硬碟傳輸尚未完整驗證，首次使用前請先備份。[檢視同步指南](../../多设备同步.md)

</details>

<details>
<summary><strong>使用統計</strong></summary>

## 使用統計

過去一週，你最常接受的是歷史指令，還是路徑建議？在「使用統計」裡切換近 7 天、近 30 天或全部時間，檢視補全次數、節省的輸入字元、活躍天數和來源分佈。預計節省時間按每秒輸入 4 個字元估算。

<p align="center"><img src="../../images/usage.png" width="580" alt="使用統計頁面，按日期顯示補全趨勢，按來源顯示佔比"><br><sub>使用統計介面，圖中為演示資料。</sub></p>

</details>

<details>
<summary><strong>隱私、權限與更新</strong></summary>

## 隱私、權限與更新

| 你關心的內容 | Beluga 如何處理 |
| --- | --- |
| 輔助功能 | 識別活動終端機，在輸入位置附近顯示面板。權限缺失或焦點不明確時，建議和插入可能受限。 |
| 智慧歷史 | 開啟記錄後，執行過的指令和工作目錄儲存在本機。可調整保留期限、關閉歷史排序或清除記錄。關閉記錄不會自動刪除舊資料。 |
| 隱私模式 | 暫停歷史記錄、歷史推薦和使用統計，隱藏已有歷史。手動退出或重啟應用後恢復原設定。Zsh 仍可能自行記錄指令。 |
| 使用統計 | 預設開啟。僅在本機按日期和來源彙總次數與字元數，不儲存指令或路徑。可以單獨暫停或清空。 |
| 聯網 | 動態工具、SSH、更新檢查和所選雲端硬碟可能訪問網路。舊版 v0.3.0 還會聯網獲取缺少的補全規格。 |

自動更新預設關閉。開啟後，Beluga 在後臺檢查、下載並驗證更新，等你正常退出時安裝。下次手動開啟就是新版本。你也可以從選單列或「關於」手動檢查。[瞭解自動更新](../../自动更新.md)

</details>

<details>
<summary><strong>檢查終端機連線</strong></summary>

## 檢查終端機連線

Beluga 重啟後，支援重連的本機終端機助手會嘗試恢復連線。「開發者」頁可以檢視工作階段、工作目錄和執行狀態。更新了助手或 Shell 整合後，已有分頁不會自動換用新程式，請新開分頁。

| 指令 | 用途 |
| --- | --- |
| `beluga status` | 檢查本機服務是否可用 |
| `beluga doctor` | 檢查終端機助手、啟動設定和輔助功能權限 |
| `beluga doctor --fix` | 備份可識別的生成指令碼，嘗試修復舊的應用路徑 |

</details>

## 參與開發

第一次貢獻可以從一個你熟悉的 CLI 規則開始。附上輸入範例、期望候選和工具版本，方便其他人復現。遇到補全問題時，請在 [GitHub Issues](https://github.com/SSBun/Beluga/issues) 提供 macOS、終端機和 Beluga 版本。提交截圖或日誌前請移除賬號、金鑰、私人路徑和指令歷史。

<details>
<summary><strong>從原始碼執行</strong></summary>

### 從原始碼執行

準備 Node.js 22、pnpm 9.11.0、Rust 1.91 或更高版本，以及 Xcode Command Line Tools。首次安裝依賴需要聯網。

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` 只啟動前端。需要本機除錯應用包時執行 `pnpm build:app`。提交更改前執行 `pnpm check` 檢查語言資源和 TypeScript。

[文件索引](../../README.md) · [終端機整合](../../终端集成.md) · [自動更新](../../自动更新.md) · [架構與驗證](../../功能与验证.md)

</details>

## 致謝與許可

Beluga 的補全引擎源自 [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)。感謝 [Fig](https://github.com/withfig/autocomplete)、[Alacritty](https://github.com/alacritty/alacritty)、[Tauri](https://github.com/tauri-apps/tauri) 和 [tldr-pages](https://github.com/tldr-pages/tldr) 社群。

專案程式碼採用 [MIT](../../../LICENSE.MIT) 或 [Apache-2.0](../../../LICENSE.APACHE) 許可。第三方元件與素材遵循[各自的許可條款](../../../public/licenses/)，其中 tldr-pages 範例採用 [CC BY 4.0](../../../public/licenses/tldr.md)。程式碼許可不額外授予白鯨圖形的再分發權或商標權。
