# 班底

**繁體中文** | [English](README.en.md)

「班底」（Bandi）是 [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)（原名「叠号」，Apache-2.0 授權）的非官方繁體中文（台灣）版。這個版本與原作者沒有隸屬關係，也沒有得到原作者背書。

原專案是建在 Tauri 2 上的 AI 助手工作台：同一個 AI 服務可以開多個互相隔離的帳號，可以把多個 AI 助手放進群組一起對話，還能操控本機與遠端電腦。完整的功能說明請看[原專案的 README](https://github.com/ldjx7/multi-agent-account-manager#readme)（簡體中文與 English）。

這個版本只發布桌面版（Windows 與 macOS），以原專案 v0.9.12 為基礎。發布標籤是 `v<上游版本>.<本版修訂號>`，例如 `v0.9.12.1`。

![班底主畫面](docs/zh-tw-fork/images/main.png)

![Google 帳號同步](docs/zh-tw-fork/images/google-account-sync.png)

畫面上的帳號是示範資料。

## 下載與安裝

安裝檔在這個倉庫的 [Releases 頁面](../../releases/latest)。

| 檔案 | 說明 |
| --- | --- |
| `bandi-windows-x64-setup.exe` | Windows 64 位元（x64）。大多數電腦用這個。 |
| `bandi-windows-x86-setup.exe` | Windows 32 位元（x86）。只有 32 位元的 Windows 10 才需要。 |
| `bandi-macos-universal.dmg` | macOS 14 以上。Apple 晶片與 Intel 都可以用。 |

同一頁還有這些檔案，一般安裝不需要下載：`bandi-macos-universal.app.tar.gz` 與 `latest.json`（軟體內建的更新功能用）、`bandi-browser-extension.zip`（選用的瀏覽器擴充功能，內容與原專案相同）、`SHA256SUMS.txt`（各檔案的 SHA-256 檢驗碼）。

### Windows

- 安裝檔沒有數位簽章，Windows 會顯示 SmartScreen 警告。按「其他資訊」，再按「仍要執行」。
- 安裝程式的語言跟隨 Windows 顯示語言：繁體中文或 English，其他語言顯示繁體中文。
- 電腦上沒有 WebView2 執行階段時，安裝程式會從 Microsoft 下載並安裝，這時需要網路。
- Windows 顯示語言是繁體中文，而且之前沒有選過語言時，介面會自動是繁體中文。其他情況請到設定 →「一般」→「介面語言」選「繁體中文」（英文介面是 Settings → General → Language）。

### macOS

- App 沒有 Apple 的簽章與公證，第一次開啟會被擋下來。到「系統設定」→「隱私權與安全性」，往下找到被擋下的提示，按「強制打開」。
- 如果 macOS 顯示 App「已損毀」，在「終端機」執行下面的指令，再開一次：

  ```
  xattr -rd com.apple.quarantine /Applications/班底.app
  ```

更詳細的安裝說明（從官方版換過來、安裝中途停下來怎麼辦）在[維護與發布](docs/zh-tw-fork/README.md)的「安裝說明」一節。

## 和原版有什麼不同

1. 繁體中文（台灣）介面，包括系統匣選單與系統通知。
2. 名稱改成「班底」，用在介面、視窗、系統匣、安裝程式與開始功能表。
3. 新增預設介面樣式「簡潔」。原來的「玻璃」樣式還在，到設定 →「外觀」→「介面風格」切換。
4. Windows 安裝程式有繁體中文，語言跟隨 Windows 顯示語言。
5. 拿掉「AI 交流群」與「Token 贊助」的入口與圖片，也不顯示原專案的贊助廣告、抽獎活動與贊助者名單。
6. 雲端同步多一個「Google 帳號」：登入一次，帳號與設定就跟著 Google 帳號到其他電腦。見 [Google 帳號同步說明](docs/zh-tw-fork/google-account-sync.md)。
7. 檢查更新只看這個倉庫的 Releases，不會被官方版的更新取代。
8. 多發布一個 Windows 32 位元版。

每一項改了哪些檔案，列在 [FORK-CHANGES.md](FORK-CHANGES.md)。

## 和官方版的關係

- 「班底」沿用原程式的資料資料夾，在 Windows 上也沿用安裝資料夾，所以原有的帳號與設定會留著。
- 在 Windows 上，官方版如果裝在預設資料夾，安裝「班底」會直接取代它。兩個版本用同一份資料，不要同時開啟。
- 要換回官方版：先解除安裝「班底」（不要勾選刪除應用程式資料的選項），再安裝官方版。
- 官方安裝檔裡的「社群平台」與「指紋瀏覽器」是原作者沒有公開原始碼的付費模組，這個倉庫建置的版本沒有這兩個功能。
- 介面語言選簡體中文或 English 時，軟體裡顯示的仍是原名「叠号」。

## 資料與隱私

- 帳號、登入狀態與設定只存放在你自己的電腦上：Windows 是 `%APPDATA%\com.ldjx.accountmanager`，macOS 是 `~/Library/Application Support/com.ldjx.accountmanager`。
- 安裝檔裡沒有任何帳號與設定，新安裝打開是空的。
- 這個版本沒有加入任何使用追蹤，也不會把資料傳給維護者。原程式的連線行為只改了兩點：檢查更新改看這個倉庫的 Releases（啟動時會連到 GitHub）；不再讀取交流群、贊助廣告與抽獎資訊。原專案 0.9 版加入的匿名使用統計、日誌上報與「官方帳號」需要在建置時填入原作者的伺服器位址，這個倉庫的發布流程沒有填，所以不會送出；設定裡仍看得到這些選項。
- 其餘的連線都來自你自己使用的功能，例如你加入的 AI 服務、Google 帳號同步（資料存進你自己的 Google 帳號）、你設定的 WebDAV 或自架同步伺服器。跨網路配對用的中繼預設關閉；它的預設位址是原作者的伺服器，可以換成自己的。
- 內建的 Google 登入要維護者在建置時設定才會有。沒有設定時，同步畫面會多出兩個欄位，讓你填自己的 OAuth 用戶端。兩種情況的做法都寫在 [Google 帳號同步說明](docs/zh-tw-fork/google-account-sync.md)。

## 還沒有實測的部分

- macOS 版還沒有在真正的 Mac 上測過。
- Windows 32 位元版還沒有在真正的 32 位元 Windows 上測過。
- 軟體內建的更新要等有第二次發布才能實測。
- Google 帳號同步只對模擬的 Google 伺服器測過，還沒有用真的 Google 帳號測過。

逐項確認用的清單在[驗收檢查清單](docs/zh-tw-fork/acceptance-checklist.md)。

## 文件

- [Google 帳號同步說明](docs/zh-tw-fork/google-account-sync.md)
- [驗收檢查清單](docs/zh-tw-fork/acceptance-checklist.md)
- [維護與發布](docs/zh-tw-fork/README.md)（發布新版、跟上游新版、在自己電腦上建置、詳細安裝說明）
- [本版改動清單](FORK-CHANGES.md)

## 自己建置

需要 Node.js 22、Rust（stable）與各平台的建置工具：Windows 是 Visual Studio Build Tools（C++ 工作負載），macOS 是 Xcode Command Line Tools。指令在[維護與發布](docs/zh-tw-fork/README.md)的「在自己電腦上建置」一節。

## 授權

Apache License 2.0，全文見 [LICENSE](LICENSE)。原作的著作權屬於原專案的作者；這個版本的修改以同一份授權釋出，改了什麼見 [FORK-CHANGES.md](FORK-CHANGES.md) 與提交歷史。
