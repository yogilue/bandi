# 班底：維護與發布

這份文件給維護這個倉庫的人看，最後附上給使用者的詳細安裝說明。一般使用者看倉庫首頁的 [README](../../README.md) 就夠了。

## 發布新版

安裝檔都在 GitHub 的機器上建置，自己的電腦不用裝任何建置工具。

1. 到 GitHub 的「Actions」頁面，選「Release (zh-TW fork)」，按「Run workflow」。如果頁面上顯示工作流程被停用的提示，先按一次啟用。
2. 輸入 `revision`：下一個還沒用過的正整數（第一次是 1）。`draft` 預設開啟，先不要關。`mac_runner` 用預設值就好。
3. 流程會建置三個安裝檔（Windows 64 位元、Windows 32 位元、macOS 通用版），再建立發布。第一次發布時實際量到的時間：兩個 Windows 版各約 10 分鐘，Mac 版約 30 分鐘，整個流程大約半小時。
4. `draft` 開啟時，建立的是草稿：只有維護者看得到，軟體內建的更新也不會看到它。下載草稿裡的安裝檔檢查過之後，在草稿上按「Publish release」才會公開。
5. 草稿不要了就直接刪掉，同一個 `revision` 可以再用一次。

Mac 版的工作如果一直停在排隊（Queued），最後顯示「The job was not acquired by Runner」，是 GitHub 那一種機器不夠，不是程式有問題。按「Re-run failed jobs」重試，或重新執行一次並把 `mac_runner` 換成另一個選項。兩種機器做出來的都是 Apple 晶片與 Intel 通用的 App。

- 發布標籤是 `v<上游版本>.<revision>`，例如 `v0.8.0.1`。
- Windows「已安裝的應用程式」裡顯示的版本仍是上游版本，例如 `0.8.0`；軟體裡「檢查更新」的畫面會顯示含修訂號的版本，例如 `0.8.0.1`。
- 原專案自己的兩個流程（發布、同步伺服器映像）和 `community.json` 已經從這個倉庫移除：流程需要原作者的金鑰，`community.json` 是原作者交流群的資料。
- 每個檔案的 SHA-256 會寫在同一次發布的 `SHA256SUMS.txt`。

## 內建 Google 登入

- 要有內建 Google 登入，先在倉庫的「Settings」→「Secrets and variables」→「Actions」新增 `MAAM_GOOGLE_CLIENT_ID` 與 `MAAM_GOOGLE_CLIENT_SECRET` 兩個倉庫密鑰，再執行發布流程。
- 沒有新增這兩個密鑰，建置出來的版本就沒有內建 Google 登入。
- 如何建立 OAuth 用戶端，見 [Google 帳號同步說明](google-account-sync.md) 裡的「給建置的人：建立內建用戶端（只要做一次）」一節。
- 用戶端密鑰只放在倉庫密鑰裡，不要寫進任何檔案，也不要提交到倉庫。編譯進安裝檔的用戶端資料是拿得出來的，這是桌面程式的正常情況；Google 帳號裡的資料另外有登入與加密保護。

## 跟上游新版

在 `main` 分支上合併上游新版。指令如下。

```
git remote add upstream https://github.com/ldjx7/multi-agent-account-manager.git
git fetch upstream --tags
git checkout main
git merge <upstream tag, e.g. v0.8.1>
npm ci
npm run gen:zh-tw
npm run build
cd src-tauri && cargo test --lib
cd .. && git push origin main
```

- 衝突多半在 `src/main.ts`。解完衝突後，確認四件事：「AI 交流群」與「Token 贊助」的入口沒有回來；「Google 帳號」還在「雲端自動同步」裡；贊助廣告與抽獎沒有出現（`src/main.ts` 的 `WELFARE_ENABLED` 是 `false`）；`npm run gen:zh-tw` 最後一行是 `0 problems`。
- 合併時，如果上游改過 `.github/workflows/release.yml`、`.github/workflows/sync-server-docker.yml`、`.github/workflows/sync-sponsors-readme.yml` 或 `community.json`，git 會問要留還是要刪：都選刪除。`README.md` 與 `README.en.md` 有衝突時保留本版的內容。
- 上游的版本號變了以後，記得把 [README](../../README.md) 裡「以原專案 v0.9.12 為基礎」那一句和 `FORK-CHANGES.md` 的第一段改成新的版本。
- `npm run gen:zh-tw` 需要 Python 3 與 Node.js。它會重新產生 `src/locales/zh-TW.ts`。台灣用語在 `scripts/zh-tw/tw_config.py`。
- `cargo test --lib` 在 Linux 上需要系統套件（webkit2gtk 等）。在 macOS 上不用另外裝。

## 在自己電腦上建置

需要 Node.js 22、Rust（stable），與平台的建置工具。Windows 需要 Visual Studio Build Tools（C++ 工作負載）。macOS 需要 Xcode Command Line Tools。

### Windows 64 位元

```
npm ci
node scripts/fetch-sing-box.mjs --targets x86_64-pc-windows-msvc
npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis --config src-tauri/tauri.desktop.conf.json
```

安裝檔會在 `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`。

### Windows 32 位元

在 64 位元的 Windows 上就可以建置，多裝一個 Rust 目標即可。

```
rustup target add i686-pc-windows-msvc
npm ci
node scripts/fetch-sing-box.mjs --targets i686-pc-windows-msvc
npm run tauri -- build --target i686-pc-windows-msvc --bundles nsis --config src-tauri/tauri.desktop.conf.json
```

安裝檔會在 `src-tauri/target/i686-pc-windows-msvc/release/bundle/nsis/`。

### macOS 通用版

```
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci
node scripts/fetch-sing-box.mjs --targets aarch64-apple-darwin,x86_64-apple-darwin
npm run tauri -- build --target universal-apple-darwin --bundles app --config src-tauri/tauri.desktop.conf.json
```

`班底.app` 會在 `src-tauri/target/universal-apple-darwin/release/bundle/macos/`。發布流程另外用 `hdiutil` 把它包成 .dmg。

### 建置時可選的變數

這些都是建置當下的環境變數，發布流程會自動帶入前三項。

- `MAAM_UPDATE_REPO`：`owner/repo` 形式。軟體內建的更新會看這個倉庫的 Releases。沒有設定這個變數，建置出來的版本不會檢查更新。
- `MAAM_FORK_REVISION`：本版修訂號。
- `MAAM_GOOGLE_CLIENT_ID` 與 `MAAM_GOOGLE_CLIENT_SECRET`：內建 Google 登入。
- `MAAM_RELAY_URL`：跨網路配對用的中繼的預設位址。沒有設定時是原作者的伺服器。

## 安裝說明（給使用者的詳細版）

### 安裝前備份

1. 先在目前的軟體裡做一份備份。
2. 開「多端加密同步」→「加密備份檔案」。
3. 匯出一份 .maam 檔。
4. 口令自己記好。

### 選哪一個檔案、怎麼核對

- Windows 大多數電腦是 64 位元，用 `bandi-windows-x64-setup.exe`。不確定的話，到 Windows 的「設定」→「系統」→「系統資訊」看「系統類型」；寫「32 位元作業系統」才用 `bandi-windows-x86-setup.exe`。
- Mac 用 `bandi-macos-universal.dmg`，Apple 晶片與 Intel 都適用。
- 想確認下載的檔案沒有被動過，可以算它的 SHA-256，再跟同一頁的 `SHA256SUMS.txt` 比對。Windows 在命令提示字元執行 `certutil -hashfile <檔案> SHA256`，macOS 在「終端機」執行 `shasum -a 256 <檔案>`。

### Windows 安裝

1. 先完全結束目前的軟體：在系統匣圖示按右鍵 →「退出叠号」（舊版繁體介面是「結束疊號」，已經是班底的話是「結束班底」）。
2. 執行下載的 `bandi-windows-x64-setup.exe` 或 `bandi-windows-x86-setup.exe`。
   安裝檔沒有數位簽章，Windows 會跳出 SmartScreen 警告：按「其他資訊」，再按「仍要執行」。

如果原本裝的是官方版，而且裝在預設資料夾，新的安裝檔會裝進同一個資料夾。帳號與設定都會留著，不管裝在哪個資料夾都一樣，資料資料夾跟官方版是同一個。原本叫「叠号」的開始功能表捷徑和桌面捷徑，安裝時會換成「班底」；「已安裝的應用程式」裡原本「叠号」的項目會移除，只留下「班底」。原本釘在工作列的「叠号」圖示還能用，名稱要等取消釘選後重新釘選才會變成「班底」。

如果官方版原本裝在自訂資料夾，新的安裝檔不會跟著裝到那裡，會裝進預設資料夾；資料還是同一份，帳號與設定都會留著。舊的那一份、它的捷徑和「已安裝的應用程式」裡的項目都會留著。之後可以移除舊的那一份，但移除時不要勾選刪除應用程式資料的選項，因為兩個版本用的是同一個資料資料夾。

安裝或移除時，如果程式還開著，會跳出這個框：

> 班底 還開著，要先關閉才能繼續。
> （舊版的名稱是「叠号」或「疊號」）
>
> 按「確定」：自動關閉它，然後繼續。
>
> 按「取消」：停止，已安裝的程式和資料都不會變動。

按「確定」，程式會自動關閉，然後繼續。按「取消」，會停止，畫面會顯示「已停止：班底 還在執行中。請先結束程式，再重新執行一次。」已安裝的程式和資料都不會變動。先關閉這個視窗，到系統匣圖示按右鍵結束程式，再重新執行一次。

檢查的是程式檔，不是名稱。舊版「叠号」還開著，也會顯示「班底」。所以框裡有寫舊版的名稱。

如果安裝時跳出「無法開啟要寫入的檔案」，按鈕是「中止」「重試」「略過」，表示舊程式還開著。先到系統匣結束舊程式，再按「重試」。不要按「略過」。

### macOS 安裝

需要 macOS 14 以上。

1. 打開 `bandi-macos-universal.dmg`。
2. 把 App 拖到「應用程式」。
   App 的名稱是「班底」。如果「應用程式」裡原本有「叠号」，把舊的丟到垃圾桶；兩個用的是同一份資料，帳號不會不見。
3. 開啟 App。因為沒有 Apple 簽章，第一次開啟會被擋下來。
4. 到「系統設定」→「隱私權與安全性」，往下找到被擋下的提示，按「強制打開」。

macOS 版的安裝還沒有實際測過。如果系統顯示 App「已損毀」，在「終端機」執行下面的指令，再開一次：

```
xattr -rd com.apple.quarantine /Applications/班底.app
```

### 裝好後確認

1. 開啟班底。
2. 到設定的「一般」→「介面語言」。
3. 確認是「繁體中文」。

Windows 顯示語言是繁體中文，而且之前沒有另外選過語言時，會自動選繁體中文。

## 已知限制

- 官方安裝檔裡的「社群平台／指紋瀏覽器」是上游沒有公開的付費模組，自己編譯的版本不會有「社群平台／指紋瀏覽器」。
- 安裝檔沒有數位簽章，Windows 和 macOS 都會警告。
- 手機版（Android、iOS）不在這個版本的範圍。
- Google 帳號同步只有電腦版有。
- 同步是合併的：在一台電腦刪除帳號，不會刪除其他電腦上的帳號；這是原本程式同步的做法，沒有改。
- 內嵌的各家 AI 網頁本身的語言由該網站決定。
- 程式檔名仍是 `multi-agent-account-manager.exe`，Windows 的安裝資料夾仍是 `Diehao`，資料資料夾也沿用上游的。這是刻意保留的，帳號與設定才會留著。
- 介面語言切到簡體中文或 English 時，軟體裡顯示的仍是上游的名稱「叠号」。
- 軟體內建的更新還沒有實測，要等第二次發布才能驗證。
- GitHub 建置流程產出的 macOS 版與 32 位元 Windows 版還沒有實測。對真的 Google 帳號的同步也還沒有實測，請照 `acceptance-checklist.md` 逐項確認。
