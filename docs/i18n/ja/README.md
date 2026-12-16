<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>macOS 向けのコンテキスト対応ターミナル補完。</strong></p>
  <p>ローカル zsh でコマンドを入力すると、コマンド、オプション、パス、履歴の候補を独立したパネルに表示します。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">ダウンロード</a></strong> · <a href="../../终端集成.md">ターミナルガイド</a> · <a href="https://github.com/SSBun/Beluga/issues">問題を報告</a></p>
  <p><a href="../../../README.md">English</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="README.md"><strong>日本語</strong></a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>アプリと README は10言語に対応しています。詳細ガイドは現在、簡体字中国語です。</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Beluga 0.2.5 の設定画面：言語選択と補完設定">
</p>

*2026-12-10 に撮影した実際の 0.2.5 設定画面です。ターミナルへの挿入や A → B 更新の検証を示すものではありません。*

## ダウンロードと初回設定

[最新リリース](https://github.com/SSBun/Beluga/releases/latest)を開いてください。**0.3.0**（macOS ビルド **8**）では、`aarch64`（Apple Silicon）と `x86_64`（Intel）用の ZIP を配布しています。展開した `Beluga.app` を Applications にコピーします。

**ad-hoc 署名を使用し、Apple の公証は受けていません。** 有料の Apple 開発者証明書は不要です。初回起動時は「システム設定 → プライバシーとセキュリティ」で手動の許可が必要になる場合があります。更新後はアクセシビリティ権限の再付与が必要になる場合もあります。0.2.0 には更新用公開鍵と endpoint がないため、一度手動で新しい版をインストールしてください。

1. Beluga のターミナル統合ページで、使用するターミナルのサポートをインストールします。
2. 権限ページから macOS のアクセシビリティ設定を開き、現在のアプリを自分で許可します。古い登録がある場合は Finder に表示する機能で現在の App を確認します。
3. 一般設定で自動補完を有効にし、新しいローカル zsh のタブまたはウインドウでコマンドを入力します。既存のシェルは自動で再接続されません。

サポートのインストール時にはバックアップを作り、`~/.zshenv` の先頭に Beluga 管理ブロックを追加し、アプリのデータディレクトリに起動スクリプトを書き込みます。既定のシェルは変更しません。最後のターミナル統合を削除すると、このブロックだけを削除します。復旧と手動編集の保護については[ターミナルガイド](../../../docs/终端集成.md)を参照してください。

## 主な機能

コマンドを思い出す手間や、長いパスを入力する手間を減らせます。

- **次に入力する内容が見つかる**：入力に合わせて、コマンドやオプションの候補を表示します。
- **意味を確認して選べる**：候補パネルでコマンドやオプションの短い説明を読めます。
- **長いパスを打ち込まずに選べる**：候補からファイルやフォルダーを選べるので、名前を最後まで入力する手間を省けます。
- **いつものターミナルで使える**：Terminal.app、iTerm2、Ghostty、Rex のローカル zsh に対応します。
- **好みに合わせられる**：Classic と Modern の表示、10言語の UI を選べます。補完はメニューバーからオン・オフできます。

[Beluga をダウンロード](https://github.com/SSBun/Beluga/releases/latest)して、次のターミナルセッションで試してみてください。

## 更新とよく使うコマンド

メニューバーまたは「このアプリについて」の更新確認から Tauri 更新ウインドウを開きます。説明はプレーンテキストです。ダウンロードは進捗表示、キャンセル、再試行に対応し、署名確認後もユーザーが再起動と更新を選ぶまでインストールしません。自動確認は起動約30秒後と24時間ごとが既定で、無効にできます。更新なしやバックグラウンドのエラーでは画面を開きません。通信やマニフェストのエラーを、最新であるかのように表示しません。

固定の[更新マニフェスト](https://github.com/SSBun/Beluga/releases/latest/download/latest.json)とリポジトリの公開鍵で、アーカイブと署名内のバージョンを検証します。これは Apple の公証とは別です。再起動すると補完の接続が切れるため、その後で新しいターミナルセッションを開いてください。[更新とリリース](../../../docs/自动更新.md)に詳細があります。

ターミナル統合ページから `beluga` コマンドをインストールし、新しい zsh セッションで実行します。

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` はローカルサービスを確認し、`doctor` は helper、シェル起動設定、アクセシビリティ状態を確認します。`doctor --fix` はアプリ生成と確認できるスクリプトをバックアップしてから古い App パスを修正し、残る項目は手動対応を案内します。コマンドは `~/.local/bin/beluga` に入り、このディレクトリを zsh の `PATH` に追加します。成功は終了コード0、問題がある場合は1です。出力は英語で、リダイレクト時や `NO_COLOR` 指定時は色を使いません。

| ローカルデータ | パス |
| --- | --- |
| 設定 | `~/Library/Application Support/Beluga/settings.json` |
| 実行状態 | `~/Library/Application Support/Beluga/state.json` |
| アプリのコマンド履歴 | `~/Library/Application Support/Beluga/history.sqlite` |
| 補完仕様 | Beluga に内蔵され、アプリとともに更新されます |

Bundle ID は `com.ssbun.beluga`、ターミナル helper は `beluga-term` です。

## 対応範囲と検証

設定とセッション履歴はローカルに保存されます。[Fig の補完仕様](../../../public/licenses/fig-autocomplete.txt) は初回からオフラインで読み込めます。動的な候補の生成時には、ネットワークに接続するローカルツールを実行することがあります。信頼できるカスタム仕様のみを使用してください。

Beluga は開発中です。ネイティブ統合は macOS、ローカル zsh、上記4種類のターミナルが対象です。macOS の最低バージョンは独立検証していません。Rex は Beluga を実行するマシン内のセッションのみが対象です。SSH、tmux、screen、その他のシェル、Linux、Windows はこの統合の対象外です。AI チャット、AWS アカウントログイン、テレメトリー、旧 InputMethodKit 拡張は移植していません。

権限不足、曖昧なフォーカス、コマンド実行中、位置取得失敗では候補表示と挿入を制限します。インストール済み・接続済みだけでは、全ターミナルの位置合わせ、選択、挿入が検証済みとは言えません。

[0.2.5 CI](https://github.com/SSBun/Beluga/actions/runs/48502918542) と[リリース処理](https://github.com/SSBun/Beluga/actions/runs/48502926904)は両アーキテクチャとも初回実行で成功しました。公開アーカイブ、チェックサム、更新署名、バンドル内のバージョンとアーキテクチャを確認し、今回の撮影では実際に0.2.5の設定画面を開きました。候補操作全体、A → B のインストールと再起動、設定保持、アクセシビリティ権限の継続は未検証です。この文書変更では単体テストやプロジェクトのテストスイートを実行しません。[機能の証拠](../../../docs/功能与验证.md)、[ターミナル検証](../../../docs/终端集成.md)、[リリースの境界](../../../docs/自动更新.md)を参照してください。

## ビルドと貢献

macOS、Node.js 22、pnpm `9.11.0`、Rust `1.91` 以降、Xcode Command Line Tools、ネット接続が必要です。通常ビルドは登録済みのアイコンを使い、再生成には Xcode `actool` と[ブランド手順](../../../assets/branding/README.md)が必要です。

リポジトリのルートで実行します。

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` はワークスペース依存とフロントエンドをビルドします。ネイティブ開発前に `beluga-term` をビルドしてください。`pnpm dev` だけではフロントエンドしか起動しません。ローカル debug App の作成：

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

helper は `Contents/Resources/bin/` に同梱します。既定は ad-hoc 署名で、既存の個人証明書は `BELUGA_SIGNING_IDENTITY` で選択できますが、公証や公開は行いません。`pnpm check` は TypeScript の確認です。`pnpm build` はネイティブビルドや操作検証の代わりにはなりません。ソースの push で CI が動き、新バージョンタグでバージョンと CHANGELOG を確認して自動公開します。

[GitHub Issues](https://github.com/SSBun/Beluga/issues)にはアプリ・macOS・ターミナルのバージョン、署名と権限の状態、再現手順、期待結果と実際の結果を記載してください。個人のパス、アカウント、鍵、コマンド履歴は削除し、貢献時は上流の著作権表示を維持してください。

## 文書とライセンス

- [文書一覧](../../../docs/README.md)：設定、トラブルシューティング、開発。
- [ターミナル統合](../../../docs/终端集成.md)：接続、復旧、検証。
- [機能と構成](../../../docs/功能与验证.md)：実装範囲と証拠。
- [自動更新](../../../docs/自动更新.md)、[CHANGELOG](../../../CHANGELOG.md)、[ブランドの出典](../../../assets/branding/README.md)。

エンジンは [Amazon Q Developer CLI v1.6.0、コミット6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)に基づきます。[MIT](../../../LICENSE.MIT)、[Apache-2.0](../../../LICENSE.APACHE)、元の著作権表示を保持し、各コンポーネントはそれぞれの条件に従います。`alacritty_terminal` は Apache-2.0 です。AWS のブランドは使用しません。ユーザー提供の鯨尾画像には別途の再配布・商標許諾がなく、コードのライセンスは追加のブランド権を与えません。[共有画像](../../../assets/branding/social-preview.png)には[編集可能な SVG](../../../assets/branding/social-preview.svg)があります。
