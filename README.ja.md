# cafe

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | 日本語 | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Português (BR)](README.pt-BR.md) | [Русский](README.ru.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/platform-macOS%2012%2B-blue.svg)](https://www.apple.com/macos)
[![Made with objc2](https://img.shields.io/badge/built%20with-objc2-9cf)](https://docs.rs/objc2)

> あなたの Mac を眠らせない。だから、**cafe**。☕

エージェントコーディングのための、小さな macOS メニューバー スリープ防止ツール。

長時間動き続けるコーディングエージェントの横で、Mac が居眠りするのは困りますよね。
**cafe** はメニューバーにコーヒーカップを置きます。クリックしてモードを選べば、
オフにするまで Mac は起き続けます。アイコンの色で状態がひと目でわかる——
`caffeinate` がまだ動いているか推測する必要はもうありません。

システム標準の `caffeinate` の上に純 Rust で構築。**WebView なし**、macOS 以外に
**依存ゼロ**——メニューバーに常駐する約 1 MB のバイナリひとつだけです。

---

## 機能

- **3 つのモード**(メニュー内で排他的):
  | モード | `caffeinate` フラグ | アイコン色 | 効果 |
  |--------|--------------------|------------|------|
  | **オフ** | — | グレーの輪郭 | スリープ防止なし |
  | **アイドル防止のみ** | `-i` | 落ち着いたアンバー | システムのアイドル スリープを防止(画面は暗転可) |
  | **スリープ防止 + 画面常時オン** | `-di` | 落ち着いたコーラル | スリープ防止**かつ**画面を常にオン |
- **タイマー付きセッション** — 30 分 / 1 時間 / 2 時間、または**カスタム…**
  (1〜1440 分)。タイマーは**現在選択中のモード**に適用されます(未起動なら
  最後に選んだモード)。実行中はカップの横に残り時間がリアルタイム表示
  (`12:34`、`1:23:45`)され、メニューのヘッダーにも同期。時間になると自動解除。
- **エージェント オンライン表示** — どのコーディング エージェントが動いているか
  をメニュー内に表示。各エージェントに専用の色ドット:🟠 Claude · 🟢 Codex ·
  🔵 WorkBuddy · 🟣 ZCode · 🟡 OpenCode。起動中=点灯、停止中=行ごと非表示。
  実行ファイルのパスと引数をカーネルから直接読み取り、メニューを開くたびと
  バックグラウンドで 60 秒ごとに更新します。
- **グローバル ホットキー** — `Ctrl+Alt+C` で 3 モードをどこからでも切り替え。
- **自動:エージェント監視***(オプトイン)* — 監視対象のエージェントが作業中は
  スリープ防止 + 画面常時オンを有効にし、終了後およそ 1 分で解除します。
  コマンドラインのセッションが対象です。Claude、Codex/ChatGPT、OpenCode の
  デスクトップアプリは点灯のみで、開いたままでも Mac は起き続けません。
  WorkBuddy と ZCode は個別のセッションがないため、アプリ起動中を対象とします。
- **ログイン時に起動** — メニュー内のトグル(LaunchAgent ベース)。
- **低バッテリー保護と通知** — バッテリー駆動で残量 20% 以下になるとスリープ
  防止をオフにします。その際、タイマー終了時、`caffeinate` が予期せず終了した
  ときに通知します。
- **設定ファイル** — `~/Library/Application Support/cafe/config.json`(起動時に
  読み込み):`low_battery_percent`(0 で無効)、`hotkey`(例 `ctrl+alt+KeyC`、
  空で無効)、`watch_agents`。初回起動はシステムの言語に従います。なお、蓋を
  閉じると Mac はスリープします。
- **日英バイリンガル** — 「言語:中文 / Language: English」メニュー項目で中国語/
  英語 UI をワンクリック切り替え(メニュー・tooltip・カウントダウン)。選択は
  永続化されます。アプリ UI は現在 中国語/英語の 2 言語に対応。
- **ひと目で分かる状態** — 中空のカップはオフ(メニューバーの明暗に追従)、
  塗りつぶしのアンバー/コーラルのカップはスリープ防止中です。
- **プロセス漏れなし。** モード切替・終了・panic(`Drop` 保証)のたびに
  `caffeinate` 子プロセスを追跡して kill。子プロセスには `-w <cafe pid>` を付け、
  cafe が `kill -9` されても孤児スリープ防止プロセスを残しません。
- **正直な UI。** `caffeinate` が外部で kill されると、数秒でアイコンがオフに
  戻ります。
- **メニューバー専用。** accessory として動作——Dock アイコンもメインウィンドウも
  ありません。
- **ユニバーサルバイナリ** — ひとつの `.app` で Apple Silicon と Intel Mac の
  両方に対応。

## 要件

- macOS 12.0(Monterey)以降
- Rust 1.85+(ソースからビルドする場合のみ)

## インストール

### 方法 A — `.app` バンドルをビルド(推奨)

```sh
git clone https://github.com/Anthemty/cafe.git
cd cafe
./make-app.sh          # dist/cafe.app を生成
open dist/cafe.app
```

自分でビルドしたアプリは ad-hoc 署名済みでそのまま起動できます。Releases から
ダウンロードしたものは公証されていないため初回はブロックされます。**システム
設定 → プライバシーとセキュリティ**で**このまま開く**をクリックしてください。

### 方法 B — 生バイナリを直接実行

```sh
cargo build --release
./target/release/cafe
```

メニューバーにコーヒーカップが現れます。クリックしてモードを選べば、
**オフ**に戻すか終了するまで Mac は起き続けます。

> 💡 生バイナリにはアプリアイコンがありません。完全な体験(アプリアイコン、
> Force Quit での正式名称、正しい LSUIElement 動作)には `make-app.sh` を
> 使ってください。

## 仕組み

cafe は `caffeinate` 子プロセスをひとつ起動して監視し、モード切替のたびに
異なるフラグで再起動します:

```
モード切替 ──► Supervisor::enter(mode) ──► 旧子プロセスを kill ──► 新規起動
                                                  │
                    (caffeinate のフラグは Mode::caffeinate_args から)
```

状態機械、エージェント判定、supervisor はユニットテスト付きの純 Rust で、その上の
AppKit 層は薄く保たれています。

## プロジェクト構成

```
src/
  main.rs         エントリーポイント、ホットキー
  app.rs          状態 ↔ supervisor ↔ UI
  controller.rs   AppKit コールバック
  menu.rs         メニュー構築
  dialog.rs       カスタムタイマーのダイアログ
  session.rs      純粋な状態機械(モード、タイマー、自動、電池)
  supervisor.rs   caffeinate 子プロセスの管理
  agents.rs       エージェント検出
  state.rs        モード、文言、設定
  login.rs        ログイン時に起動
  system.rs       電池、通知、システム言語
  icon.rs         カップアイコンとエージェントのドット
make-app.sh       .app バンドルのビルドとアプリアイコン生成
resources/        生成されたアイコンアセット(AppIcon.icns)
```

## 開発

```sh
cargo build         # デバッグビルド
cargo test          # ユニットテスト
cargo clippy        # lint
./make-app.sh       # リリース用 .app
```

## なぜ `caffeinate -i &` ではだめなのか?

それでも動きます——でもそのうち存在を忘れ、夜のまま出かけ、戻ってきたら
熱いノート PC と空のバッテリー、という経験はありませんか?cafe は状態を
**可視化**(アイコンの色)し、オフにするのもワンクリックです。

## ロードマップ

今後の予定(未実装):
- [ ] Homebrew tap
- [ ] 署名/notarization 済みビルド

## コントリビューション

歓迎します!まず issue を立てて変更内容を相談してください。提出前に
`cargo fmt`、`cargo clippy`、`cargo test` を実行してください。

## ライセンス

このプロジェクトは [MIT License](LICENSE) の下で公開されています。

Copyright © 2026 [Anthemty](https://github.com/Anthemty).
