<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Beluga のシロイルカのアイコン">
  <h1>Beluga</h1>
  <p><strong>入力も、覚えるコマンドも、もっと少なく。</strong><br>Mac の Zsh に IDE のような自動補完を。<br>いつものターミナルで Git のブランチを選び、オプションの意味を調べ、先週のビルドコマンドを探せます。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>macOS 版をダウンロード · v1.1.2</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip"><strong>Intel</strong></a> · <a href="#setup">クイックスタート</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="README.md"><strong>日本語</strong></a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Beluga に表示された Git コマンド、ローカルブランチ、pnpm スクリプト、オプションの説明"></a><br><sub>Beluga に表示された Git コマンド、ローカルブランチ、pnpm スクリプト、オプションの説明 · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Beluga でできること

| やりたいこと | 試してみましょう |
| --- | --- |
| 名前をうろ覚えのオプションを探す | `git status --` と入力し、説明を読みながら選ぶ |
| 以前のブランチに戻る | `git switch ` と入力し、現在のリポジトリのローカルブランチから選ぶ |
| プロジェクトのスクリプトを実行する | `pnpm run ` と入力し、プロジェクトの `package.json` にあるスクリプトを確認する |
| 深い階層のディレクトリに移動する | `cd ` と入力し、ディレクトリを1階層ずつ選んで Tab キーで補完する |
| 先週実行したコマンドを探す | `Ctrl+R` を押し、プロジェクトや日付、実行結果で絞り込む |
| 次の操作を入力する | `git add` の後によく `git commit` を実行すると、ローカル履歴をもとに候補が表示されます。実行するタイミングは自分で決められます。 |

<a name="setup"></a>

## 初めての補完

Beluga は macOS のメニューバーに常駐するアプリです。**Terminal.app、iTerm2、Ghostty、Kaku、Rex** で Zsh を開くと、カーソルのそばに補完候補が表示されます。プロンプトや配色、ターミナルのレイアウトはそのまま使えます。

**macOS 版をダウンロード** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip) · [その他のバージョン](https://github.com/SSBun/Beluga/releases/latest)

> **インストール前にご確認ください**　このバージョンはアドホック署名を使用しており、Apple の公証は受けていません。初回起動時に、macOS の「プライバシーとセキュリティ」で手動の許可を求められる場合があります。ターミナルサポートのインストール時には、既存の `~/.zshenv` をバックアップしてから、Beluga が管理する起動設定を追加します。デフォルトのシェルは変わりません。

1. ZIP ファイルを展開し、`Beluga.app` を「アプリケーション」フォルダにドラッグして開きます。
2. 「ターミナル連携」でお使いのターミナルを探し、「連携を設定」をクリックします。
3. 「権限」から macOS のアクセシビリティ設定を開き、現在の Beluga にアクセスを許可します。「一般」に戻り、「自動補完」がオンになっていることを確認します。
4. Zsh の新しいタブを開き、`git sta` と入力します。`status` を選んで Tab キーを押し、コマンドラインが `git status` に変われば準備完了です。

<details>
<summary>候補が表示されない場合や、ターミナル連携を解除したい場合は？</summary>

まず、Beluga が起動していて、現在のウインドウで対応ターミナルと Zsh を使っていることを確認します。更新後にパネルが表示されなくなった場合は、「アクセシビリティ」で許可したアプリが現在インストールされているものか確認してください。

「ターミナル連携」でコマンドラインツールをインストール済みなら、新しいタブで `beluga doctor` を実行すると、サービス、起動スクリプト、権限を確認できます。最後のターミナルの統合を解除すると、Beluga は自身が管理する設定ブロックを削除します。起動ファイルを手動で編集した場合は、先に[復旧手順](../../终端集成.md)をご覧ください。

</details>

### 対応ターミナルと互換性

モードが未設定の場合、新しい Zsh セッションでは試験的な ZLE を使い、Zsh が外部コマンドを直接起動します。候補が表示されない場合やプラグインと競合する場合は、ターミナル連携で PTY を選び、新しいタブを開いてください。

## 使い方とショートカット

<details>
<summary><strong>コマンドラインで使い方を調べる</strong></summary>

## コマンドラインで使い方を調べる

コマンドを選ぶと、候補の横に使い方が表示されます。この機能は「一般 → コマンドの説明」でオン・オフを切り替えられます。見慣れない引数があれば、まずローカルの `man` ページの抜粋を読み、[tldr-pages の使用例](../../内置命令示例.md)からコマンドをコピーして、用途に合わせて書き換えてみてください。表示内容はコマンドやお使いの Mac で参照できるマニュアルによって異なります。

よく使う [Fig の補完仕様](../../内置补全规格.md)と使用例はアプリに同梱されているため、初回からオフラインで参照できます。動的な候補の生成時には、ネットワークに接続するローカルツールを呼び出すことがあります。

### プロジェクトに合わせて候補を表示する

同じ `git ` という入力でも、Beluga は現在のディレクトリで使ったことのあるコマンドを優先して表示できます。`git add ` と入力すると、作業ツリー内のファイルも候補に表示されます。別のプロジェクトに移ると、コマンドパネルには近くの `package.json` やロックファイルに応じて npm、pnpm、Yarn のいずれかのスクリプトが並びます。

「一般」で表示スタイルを Classic と Modern から選べます。表示言語は10言語からいつでも選べます。一時的に候補が不要なときは、メニューバーから補完をオフにできます。

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">npm コマンドの自動補完デモを見る（11 秒、1080p）</a></p>

</details>

<details>
<summary><strong>スマート履歴と次のコマンドの予測 · 長いコマンドを編集可能なスニペットとして保存する</strong></summary>

<a name="history"></a>

## 前回の続きから始める

### スマート履歴と次のコマンドの予測

先週ビルドに成功したことは覚えていても、コマンドが思い出せないときは、`Ctrl+R` を押し、検索範囲を「現在のプロジェクト」に切り替えて、「過去7日間」と「成功」を選びます。選択したコマンドは `Ctrl+F` でお気に入りに追加したり、`Ctrl+T` でスニペットにしたりできます。

たとえば `git add` の後によく `git commit` を実行していると、Beluga はローカルの履歴、プロジェクト、直前のコマンドの実行結果から次のコマンドを予測できます。予測を採用しても、コマンドが入力されるだけです。コマンド履歴を残したまま、予測だけをリセットできます。

### コマンドパネルとショートカット

| デフォルトのキー | ローカルの Zsh での動作 |
| --- | --- |
| `Ctrl+G` | コマンドパネルを開き、履歴、お気に入り、予測、プロジェクトのスクリプト、スニペット、登録済みの CLI を検索する |
| `F2` | コマンドパネルで候補の取得元を切り替える |
| `Enter` / `Esc` | `Enter` でパネルの選択項目を挿入する。`Esc` でパネルを閉じ、入力途中の内容とカーソル位置を元に戻す |
| `Ctrl+R` | 履歴検索を開く |
| `Ctrl+X`、続けて `n` | 次のコマンドの予測を採用する |

「ショートカット」では、パネルの表示、履歴検索、予測の採用に使うキー操作を記録したり、無効にしたり、初期設定に戻したりできます。変更は新しいターミナルセッションから有効になります。Zsh で独自に設定した既存のキーバインドが優先されます。

### 長いコマンドを編集可能なスニペットとして保存する

「コマンドスニペット」でスニペットを新規作成し、トリガーに `glog`、テンプレートに次の行を入力します。

```text
git log --author="${1:名前}" --since="${2:1 week ago}" --oneline${0}
```

ターミナルで `glog` と入力してスニペットを選ぶと、すぐに作成者名を編集できます。Tab キーで期間の指定に移り、Shift+Tab で戻ります。`${0}` は最後にカーソルを置く位置を指定します。スニペットは JSON 形式でインポート・エクスポートできます。特定のプロジェクトとそのサブディレクトリだけで使うように設定することもできます。

</details>

<details>
<summary><strong>リモート補完 (試験的機能)</strong></summary>

<a name="ssh"></a>

## リモート補完

「ターミナル連携」で `beluga` コマンドラインツールをインストールし、新しいタブを開きます。「SSH 補完」でパネルが有効になっていることを確認し、信頼できる Linux ホストに接続します。

```sh
beluga ssh user@host
```

`docker lo` と入力し、候補から `logs` を選びます。すべてのコンテナを一覧表示したいときは、`docker container ls --al` と入力すると、`--all` の意味を確認できます。

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![リモート補完の候補に load、login、logout、logs が並ぶ画面](../../images/docker.png) | ![リモート補完で、すべてのコンテナを一覧表示する --all の説明が表示された画面](../../images/nested2.png) |

**実験的な機能です**　コマンドとオプションは内蔵の補完仕様を参照し、ファイルとディレクトリは接続先の Zsh が検索します。静的な候補が表示されても、そのツールが接続先にインストールされているとは限りません。現在は1段階の接続にのみ対応しており、接続先で SSH の Unix ソケット転送が許可されている必要があります。常駐サービスは不要で、通常の `ssh` の動作も変わりません。[接続要件と許可の範囲を確認する](../../终端集成.md#ssh-远程补全原型)

接続先では `Ctrl+N` / `Ctrl+P` で候補を選び、Tab キーで挿入し、`Ctrl+G` でパネルを閉じます。ショートカットの動作は接続先の既存の Zsh キーバインドに左右されます。SSH の設定をオフにしても、変更が反映されるのは新しい接続からです。

</details>

<details>
<summary><strong>補完をカスタマイズする · チームのツールに補完機能を追加する</strong></summary>

<a name="extensions"></a>

## 補完をカスタマイズする

### ビジュアルエディタまたは JSON でルールを定義する

チームで `mycli deploy --env` を使ってデプロイ先の環境を選ぶとします。次のルールを JSON ファイルに保存し、「補完拡張」でインポートして、内容を確認してから有効にします。`mycli deploy --env pr` と入力すると、候補に `production` が表示されます。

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

インポートしたルールはデフォルトでは無効です。ルールから任意のスクリプトを実行することはできません。ディレクトリの内容を一覧表示するには、別途許可が必要です。[コミュニティのルール例](../../../extensions/README.md)をもとに作成することもできます。

### 既存のツールを使って引数の説明を表示する

- **ローカルのヘルプを読み込む**　「補完拡張 → 信頼する CLI のヘルプ」にプログラムの絶対パスを入力します。読み込みまたは更新をクリックすると、Beluga は現在のユーザーの権限で、そのプログラムに `--help` を付けて実行します。通常の補完には保存済みの結果を使います。信頼できるプログラムだけを追加してください。
- **AI でルールの下書きを作る**　拡張機能のページで「？」をクリックし、ルール生成用のプロンプトをコピーします。機密情報を取り除いたヘルプテキストをお好みの AI アシスタントに渡し、生成された JSON を確認してからインポートできます。Beluga がこれらの内容を自動でアップロードすることはありません。
- **SSH で使う**　デフォルトではカスタムルールは共有されません。今回の接続で `mycli` のグローバルルールから静的な候補を取得するには、まずそのルールを有効にしてから `beluga ssh --extension mycli user@host` を実行します。プロジェクト固有のルールやローカルディレクトリへのアクセス権限は接続先と共有されません。

<p align="center"><img src="../../images/custom.png" width="360" alt="SSH セッションで mycli の環境を指定する引数が production に補完された画面"></p>

</details>

<details>
<summary><strong>複数の Mac 間で同期する</strong></summary>

<a name="sync"></a>

## 複数の Mac 間で同期する

「同期」でクラウドストレージが管理するフォルダを選びます。1台目の Mac で同期用ディレクトリを作成し、もう1台の Mac から参加します。デフォルトではデータを暗号化するため、復旧キーは同期データと分けてパスワードマネージャーに保管してください。ファイルの転送には、普段お使いのクラウドストレージのアプリを使います。

- 表示言語、補完のスタイル、ドキュメント表示のオン・オフ、ショートカットを同期できます。グローバルスニペットとグローバル拡張は個別に同期対象に追加します。
- すぐに同期することも、30秒ごとにディレクトリを確認することもできます。競合が発生したら、残すバージョンを選びます。
- コマンド履歴、プロジェクトごとの適用範囲、信頼できる CLI への許可設定はローカルに残ります。平文の JSON は、信頼できる非公開ディレクトリでのみ使用してください。読み取り権限があれば内容を閲覧でき、書き込み権限があれば変更できます。

同期はデフォルトではオフです。実機の Mac 2台を使ったクラウドストレージ経由の転送は、まだ十分に検証できていません。初めて使う前にバックアップを取ってください。[同期ガイドを見る](../../多设备同步.md)

</details>

<details>
<summary><strong>使用統計</strong></summary>

<a name="stats"></a>

## 使用統計

この1週間で最もよく採用した候補は、履歴のコマンドでしょうか。それともパスでしょうか。「使用状況」では、過去7日間、過去30日間、全期間を切り替えて、補完回数、入力を省けた文字数、利用日数、候補の取得元別の内訳を確認できます。短縮できた時間は、1秒に4文字入力すると仮定して算出します。

<p align="center"><img src="../../images/usage.png" width="580" alt="日別の補完回数の推移と候補の取得元別の割合を示す使用統計画面"><br><sub>使用統計の画面です。表示されているのはデモ用のデータです。</sub></p>

</details>

<details>
<summary><strong>プライバシー、権限、アップデート</strong></summary>

<a name="privacy"></a>

## プライバシー、権限、アップデート

| 項目 | Beluga での扱い |
| --- | --- |
| アクセシビリティ | アクティブなターミナルを識別し、入力位置の近くにパネルを表示します。権限が不足している場合やフォーカスの位置が不明な場合は、候補の表示や挿入が制限されることがあります。 |
| スマート履歴 | 記録をオンにすると、実行したコマンドと作業ディレクトリをローカルに保存します。保存期間の変更、履歴に基づく並べ替えの無効化、記録の消去ができます。記録をオフにしても、以前のデータは自動では削除されません。 |
| プライバシーモード | 履歴の記録、履歴に基づく候補の表示、使用統計の集計を一時停止し、既存の履歴を非表示にします。手動でモードを解除するかアプリを再起動すると、元の設定に戻ります。Zsh 自体は引き続きコマンドを記録する場合があります。 |
| 使用統計 | デフォルトではオンです。日付と候補の取得元ごとに回数と文字数をローカルでのみ集計し、コマンドやパスは保存しません。統計だけを一時停止したり、消去したりできます。 |
| ネットワーク通信 | 動的な候補の生成に使うツール、SSH、アップデートの確認、選択したクラウドストレージがネットワークに接続する場合があります。旧バージョンの v0.3.0 では、不足している補完仕様もネットワーク経由で取得します。 |

自動更新はデフォルトではオフです。オンにすると、Beluga はバックグラウンドでアップデートの確認、ダウンロード、検証を行い、アプリを通常の手順で終了するときにインストールします。次に手動で開くと、新しいバージョンが起動します。メニューバーまたは「このアプリについて」から手動でアップデートを確認することもできます。[自動更新の詳細](../../自动更新.md)

</details>

<details>
<summary><strong>ターミナルの接続を確認する</strong></summary>

<a name="troubleshooting"></a>

## ターミナルの接続を確認する

Beluga を再起動すると、再接続に対応したローカルのターミナルヘルパーが接続の復旧を試みます。「開発者」ページでは、セッション、作業ディレクトリ、稼働状況を確認できます。ヘルパーやシェル統合を更新しても既存のタブは自動で新しいプログラムに切り替わらないため、新しいタブを開いてください。

| コマンド | 用途 |
| --- | --- |
| `beluga status` | ローカルサービスが利用可能か確認する |
| `beluga doctor` | ターミナルヘルパー、起動設定、アクセシビリティ権限を確認する |
| `beluga doctor --fix` | 自動生成されたと識別できるスクリプトをバックアップし、古いアプリのパスの修正を試みる |

</details>

<a name="contributing"></a>

## 開発に参加する

初めての方は、使い慣れた CLI の補完ルールを1つ作るところから始めてみてください。入力例、期待する候補、ツールのバージョンを添えると、ほかの人も同じ状況を再現しやすくなります。補完に問題がある場合は、macOS、ターミナル、Beluga のバージョンを添えて [GitHub Issues](https://github.com/SSBun/Beluga/issues) でご報告ください。スクリーンショットやログを投稿する前に、アカウント情報、鍵、個人用のパス、コマンド履歴を削除してください。

<a name="build"></a>

<details>
<summary><strong>ソースコードから実行する</strong></summary>

### ソースコードから実行する

Node.js 22、pnpm 9.11.0、Rust 1.91 以降、Xcode Command Line Tools を用意してください。依存関係の初回インストールにはインターネット接続が必要です。

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` で起動するのはフロントエンドのみです。ローカルでデバッグ用のアプリバンドルが必要な場合は `pnpm build:app` を実行します。変更を提出する前に `pnpm check` を実行し、言語リソースと TypeScript をチェックしてください。

[ドキュメント一覧](../../README.md) · [ターミナル連携](../../终端集成.md) · [自動更新](../../自动更新.md) · [アーキテクチャと検証](../../功能与验证.md)

</details>

## 謝辞とライセンス

Beluga の補完エンジンは [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f) をベースにしています。[Fig](https://github.com/withfig/autocomplete)、[Alacritty](https://github.com/alacritty/alacritty)、[Tauri](https://github.com/tauri-apps/tauri)、[tldr-pages](https://github.com/tldr-pages/tldr) の各コミュニティに感謝します。

このプロジェクトのコードは [MIT](../../../LICENSE.MIT) または [Apache-2.0](../../../LICENSE.APACHE) ライセンスのもとで提供されます。サードパーティのコンポーネントと素材には[それぞれのライセンス条件](../../../public/licenses/)が適用されます。tldr-pages の使用例は [CC BY 4.0](../../../public/licenses/tldr.md) に従います。コードのライセンスによって、シロイルカの図柄の再配布権や商標権が追加で付与されることはありません。
