# cafe

[English](README.md) | [简体中文](README.zh-CN.md) | 繁體中文 | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Português (BR)](README.pt-BR.md) | [Русский](README.ru.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/platform-macOS%2012%2B-blue.svg)](https://www.apple.com/macos)
[![Made with objc2](https://img.shields.io/badge/built%20with-objc2-9cf)](https://docs.rs/objc2)

> 讓你的 Mac 不再打瞌睡——所以它叫 **cafe**。☕

一款為 agent 編程場景打造的小巧 macOS 選單列防休眠工具。

受不了 Mac 在 agent 長時間跑任務時打瞌睡?**cafe** 會在你的選單列放一杯咖啡。
點開選個模式,Mac 就一直保持清醒,直到你手動關掉。圖示顏色一眼可辨狀態——
再也不用猜 `caffeinate` 是不是還在跑。

純 Rust 建置,基於系統內建的 `caffeinate`,**沒有 WebView**,除 macOS 外**零依賴**
——只有一個常駐選單列的 ~1 MB 執行檔。

---

## 功能

- **三種模式**(選單內互斥):
  | 模式 | `caffeinate` 參數 | 圖示顏色 | 效果 |
  |------|--------------------|----------|------|
  | **關閉** | — | 灰色空心 | 不防休眠 |
  | **僅防休眠** | `-i` | 柔和琥珀 | 防止系統閒置休眠;螢幕可能變暗 |
  | **防休眠 + 常亮** | `-di` | 柔和珊瑚 | 防止休眠**且**螢幕常亮 |
- **定時工作階段** — 保持清醒 30 分鐘 / 1 小時 / 2 小時,或選**自訂…**(1–1440 分鐘)。
  定時作用於**目前選定的模式**(未啟用時用上次手選的模式)。執行期間,剩餘時間
  在咖啡杯旁即時跳動(`12:34` 或 `1:23:45`),選單標題同步顯示;時間到自動解除。
- **Agent 線上燈** — 選單即時顯示哪些編程 agent 正在執行,各自專屬彩點:
  🟠 Claude · 🟢 Codex · 🔵 WorkBuddy · 🟣 ZCode · 🟡 OpenCode。線上點亮,
  離線整行隱藏。直接從核心讀取程序的執行檔路徑和參數——每次打開選單即時
  重新整理,背景每 60 秒重新整理一次。
- **全域快速鍵** — `Ctrl+Alt+C` 在三個模式間循環切換,任何應用程式下都有效。
- **自動:監測 Agent***(可選)* — 被監測的 agent 在工作時進入防休眠+常亮,
  結束後約一分鐘內解除。命令列工作階段會觸發;Claude、Codex/ChatGPT、OpenCode
  的桌面應用程式只亮燈,開著它們不會讓 Mac 一直不睡。WorkBuddy 和 ZCode 沒有
  可單獨辨識的工作階段,應用程式開著即算。
- **登入時啟動** — 選單一鍵開關(基於 LaunchAgent)。
- **低電量保護與通知** — 使用電池且電量 ≤20% 時自動關閉防休眠。關閉時、定時
  結束時、`caffeinate` 意外結束時都會發出通知。
- **設定檔** — `~/Library/Application Support/cafe/config.json`,啟動時讀取:
  `low_battery_percent`(0 為關閉)、`hotkey`(如 `ctrl+alt+KeyC`,留空關閉)、
  `watch_agents`。首次啟動跟隨系統語言。注意:闔上螢幕 Mac 仍會休眠。
- **中英雙語** — 「語言:中文 / Language: English」一鍵切換中英文介面
  (選單、tooltip、倒數計時),選擇會保存。應用程式介面目前支援中/英文。
- **狀態一目了然** — 空心杯表示關閉,並跟隨選單列明暗;實心琥珀或珊瑚色杯
  表示防休眠中。
- **程序絕不外漏。** 每次切換模式和結束(含 panic 的 `Drop` 兜底)都會追蹤並
  結束 `caffeinate` 子程序;子程序還帶 `-w <cafe pid>`,即使 cafe 被 `kill -9`
  也不會留下孤兒防休眠程序。
- **誠實的介面。** `caffeinate` 被外部刪除時,圖示數秒內回到關閉狀態,絕不
  說謊。
- **純選單列應用程式。** 以 accessory 方式執行——無 Dock 圖示,無主視窗。
- **通用二進位** — 一個 `.app` 同時支援 Apple Silicon 和 Intel Mac。

## 系統需求

- macOS 12.0(Monterey)或以上
- Rust 1.85+(僅從原始碼建置時需要)

## 安裝

### 方式 A — 建置 `.app` 包(建議)

```sh
git clone https://github.com/Anthemty/cafe.git
cd cafe
./make-app.sh          # 產出 dist/cafe.app
open dist/cafe.app
```

自行建置的應用程式帶 ad-hoc 簽章,可直接執行。從 Releases 下載的版本未經
公證,首次打開會被攔截:前往**系統設定 → 隱私權與安全性**,按**仍要打開**。

### 方式 B — 直接執行裸執行檔

```sh
cargo build --release
./target/release/cafe
```

選單列出現咖啡杯。點開選個模式,Mac 就一直保持清醒,直到切回**關閉**或結束。

> 💡 裸執行檔沒有應用程式圖示;想要完整體驗(應用程式圖示、Force Quit 中的
> 正式名稱、規範的 LSUIElement 行為)請用 `make-app.sh`。

## 運作原理

cafe 啟動並監管單一 `caffeinate` 子程序,切換模式時以不同參數重新啟動它:

```
模式切換 ──► Supervisor::enter(mode) ──► 結束舊子程序 ──► 啟動新子程序
                                                  │
                        (caffeinate 參數來自 Mode::caffeinate_args)
```

狀態機、agent 比對和 supervisor 都是附單元測試的純 Rust,上層的 AppKit
保持很薄。

## 專案結構

```
src/
  main.rs         進入點、全域快速鍵
  app.rs          狀態 ↔ supervisor ↔ 介面
  controller.rs   AppKit 回呼
  menu.rs         選單建置
  dialog.rs       自訂定時彈窗
  session.rs      純狀態機(模式、定時、自動、電量)
  supervisor.rs   caffeinate 子程序生命週期
  agents.rs       agent 程序偵測
  state.rs        模式、文字、設定
  login.rs        登入時啟動
  system.rs       電量、通知、系統語言
  icon.rs         杯子圖示與 agent 彩點
make-app.sh       建置 .app 包並產生應用程式圖示
resources/        產生的圖示資源(AppIcon.icns)
```

## 開發

```sh
cargo build         # debug 建置
cargo test          # 執行單元測試
cargo clippy        # lint
./make-app.sh       # 完整 release .app
```

## 為什麼不直接 `caffeinate -i &`?

可以——但你會忘了它在跑,晚上闔上螢幕走人,回來收穫一台滾燙、電池見底的筆電。
cafe 讓狀態**可見**(圖示顏色),關掉也只需一下。

## 路線圖

計畫中的功能(尚未實作):
- [ ] Homebrew tap
- [ ] 簽署/公證建置

## 貢獻

歡迎貢獻!請先開 issue 討論你想修改的內容。提交前請跑 `cargo fmt`、
`cargo clippy` 和 `cargo test`。

## 授權條款

本專案基於 [MIT License](LICENSE) 開源。

Copyright © 2026 [Anthemty](https://github.com/Anthemty).
