# 班底：建置與安裝步驟

「班底」是 [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)（原名「叠号」）的繁體中文版。

## 這個版本改了什麼

- 加入繁體中文介面，包含系統匣選單與系統通知。
- 名稱改成「班底」（軟體介面、視窗、系統匣、安裝程式、開始功能表）。
- 加入新的預設介面樣式「簡潔」；在設定 →「外觀」→「介面風格」可以切回原來的「玻璃」樣式。
- Windows 安裝程式的語言跟隨 Windows 顯示語言：繁體中文或 English，其他 Windows 語言顯示繁體中文。
- 拿掉「AI 交流群」與「Token 贊助」的入口與圖片。
- 雲端同步多一個「Google 帳號」。登入一次，帳號與設定就跟著 Google 帳號到其他電腦；建置時可以帶入內建的 Google 登入，使用者不用填任何東西。
- 檢查更新改成只看自己這個 fork 的發布，不會被官方版蓋掉。

## 修改包裡有什麼

- `patches/`：一組 .patch 檔，用 `git am` 依序套用。
- `docs/`：這幾份文件（套用後也會在倉庫的 `docs/zh-tw-fork/` 裡）。
- 基礎版本：上游 v0.8.0，基礎提交是 `86049d670bdad731fc23c75c91815340e1fcc2c0`。
- 上游專案：https://github.com/ldjx7/multi-agent-account-manager （Apache-2.0 授權）。

## 需要準備什麼

- 一個 GitHub 帳號。
- 一台裝了 git、而且已經能把程式推上你的 GitHub 的電腦。Mac 或 Windows 都可以，這部分可以交給 Codex 做。
- 編譯在 GitHub 的伺服器上做，自己的電腦不用裝編譯工具。
- 公開倉庫使用 GitHub Actions 不用付費。

## 步驟一：在 GitHub 網站建立自己的 fork

1. 登入 GitHub。
2. 開啟上游專案頁面。
3. 按右上角「Fork」。
4. 建立自己的 fork。
5. 保持公開（Public）。

## 步驟二：在電腦上套用修改包

這一步可以交給 Codex 做。

```
git clone https://github.com/<你的 GitHub 帳號>/multi-agent-account-manager.git
cd multi-agent-account-manager
git checkout -b zh-tw 86049d670bdad731fc23c75c91815340e1fcc2c0
git am <修改包的路徑>/patches/*.patch
git push -u origin zh-tw
```

在 Windows 上請用「Git Bash」執行這些指令，Windows 內建的命令提示字元不會展開 `*.patch`。

如果 `git am` 中途停下來，先執行 `git am --abort`，不要硬改，把畫面上的訊息交回來處理。

如果 git 顯示不知道提交者身分，先執行下面兩行再重跑 `git am`：

```
git config user.name "<你的名字>"
git config user.email "<你的信箱>"
```

## 步驟三：在 GitHub 網站改預設分支

手動執行的流程要放在預設分支上，「Actions」頁面才看得到。

1. 到自己 fork 的「Settings」→「General」→「Default branch」。
2. 把預設分支換成 `zh-tw`。

## 步驟四：在 GitHub 網站執行建置流程

1. 開「Actions」頁面。
2. 第一次會看到要求確認啟用的按鈕，按下啟用按鈕。
3. 在左邊選「Release (zh-TW fork)」。
4. 選用：在執行前，可在倉庫的「Settings」→「Secrets and variables」→「Actions」新增 `MAAM_GOOGLE_CLIENT_ID` 和 `MAAM_GOOGLE_CLIENT_SECRET` 兩個倉庫密鑰。建置出來的版本就會有內建 Google 登入。不新增也可以，建置出來的版本就沒有內建登入。
5. 按「Run workflow」。
6. 分支選 `zh-tw`。
7. 在「revision」填 `1`。
8. 再按綠色的「Run workflow」。

建議把上游原本的兩個流程停用：「Build installers」與「Build Sync Server Docker」。在「Actions」左邊按一下該流程，按右上角「…」，再按「Disable workflow」，它們需要上游自己的金鑰，在 fork 裡執行只會失敗。

這個流程會編譯 Windows 64 位元安裝檔與 macOS 通用版（Intel 與 Apple 晶片都能用），預估要 20 到 40 分鐘。

這個流程檔是照上游的流程改的，還沒有在 GitHub 上實際跑過。第一次執行如果失敗，把失敗那一步的記錄交回來。

## 步驟五：下載安裝檔

1. 流程跑完後，到 fork 的「Releases」頁面。
2. 頁面會有一個 `v0.8.0.1`。
3. 裡面有 Windows 的 `-setup.exe` 和 macOS 的 `.dmg`。
4. 還有 `.app.tar.gz` 與 `latest.json`，這兩個檔案是給軟體內建的更新功能用的，不用下載。
5. 還有 `account-manager-browser-extension.zip`，這是瀏覽器擴充功能的壓縮檔，內容跟上游發布的相同，需要用到時才下載。

版本號規則是 `v<上游版本>.<fork 修訂號>`，例如 `v0.8.0.1` 和 `v0.8.0.2`，同一個修訂號不能用第二次。

## 步驟六：安裝

### 安裝前備份

1. 先在目前的軟體裡做一份備份。
2. 開「多端加密同步」→「加密備份檔案」。
3. 匯出一份 .maam 檔。
4. 口令自己記好。

### Windows 安裝

1. 先完全結束目前的軟體：在系統匣圖示按右鍵 →「退出叠号」（舊版繁體介面是「結束疊號」，已經是班底的話是「結束班底」）。
2. 執行下載的 `-setup.exe`。
   安裝檔沒有數位簽章，Windows 會跳出 SmartScreen 警告：按「其他資訊」，再按「仍要執行」。

如果原本裝的是官方版，而且裝在預設資料夾，新的安裝檔會裝進同一個資料夾。帳號與設定都會留著，不管裝在哪個資料夾都一樣，資料資料夾跟官方版是同一個。原本叫「叠号」的開始功能表捷徑和桌面捷徑，安裝時會換成「班底」；「已安裝的應用程式」裡原本「叠号」的項目會移除，只留下「班底」。原本釘在工作列的「叠号」圖示還能用，名稱要等取消釘選後重新釘選才會變成「班底」。

如果官方版原本裝在自訂資料夾，新的安裝檔不會跟著裝到那裡，會裝進預設資料夾；資料還是同一份，帳號與設定都會留著。舊的那一份、它的捷徑和「已安裝的應用程式」裡的項目都會留著。之後可以移除舊的那一份，但移除時不要勾選刪除應用程式資料的選項，因為兩個版本用的是同一個資料資料夾。

如果電腦上原本裝的是「官方版加上繁體補丁」的版本，裝新的安裝檔就會整個換掉，不用先移除。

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

1. 打開 `.dmg`。
2. 把 App 拖到「應用程式」。
   App 的名稱是「班底」。如果「應用程式」裡原本有「叠号」，把舊的丟到垃圾桶；兩個用的是同一份資料，帳號不會不見。
3. 開啟 App。因為沒有 Apple 簽章，第一次開啟會被擋下來。
4. 到「系統設定」→「隱私權與安全性」，往下找到被擋下的提示，按「強制打開」。

macOS 版的安裝還沒有實際測過。如果系統顯示 App「已損毀」，在「終端機」執行下面的指令，再開一次：

```
xattr -cr /Applications/班底.app
```

### 裝好後確認

1. 開啟班底。
2. 到設定的「一般」→「介面語言」。
3. 確認是「繁體中文」。

Windows 顯示語言是繁體中文，而且之前沒有另外選過語言時，會自動選繁體中文。

## 之後要更新時怎麼做

只改 fork 自己的東西時，照下面做。

1. 把修改提交到 `zh-tw` 分支並推上去。
2. 到「Actions」執行一次「Release (zh-TW fork)」。
3. 「revision」填下一個數字，例如 `2` 或 `3`。
4. 已安裝的班底在設定的「檢查更新」會找到新版，可以直接更新。

軟體內的自動更新還沒有實際測過，要等第二次發布才能驗證。

設定裡顯示的版本仍是上游版本（例如 `0.8.0`）；檢查更新視窗顯示的是含修訂號的版本（例如 `0.8.0.1`）。

## 要跟上游新版時怎麼做（給 Codex 看的）

這一段是給 Codex 看的。

```
git remote add upstream https://github.com/ldjx7/multi-agent-account-manager.git
git fetch upstream --tags
git checkout zh-tw
git rebase <上游的新版本標籤，例如 v0.8.1>
npm ci
npm run gen:zh-tw
npm run build
cd src-tauri && cargo test --lib
```

`src/main.ts` 很大，衝突多半在這個檔案，解衝突後要確認三件事：

1. 「AI 交流群」和「Token 贊助」的入口沒有跟著上游的修改跑回來。
2. 「雲端自動同步」分頁裡的「Google 帳號」還在。
3. `npm run gen:zh-tw` 最後一行是「0 problems」。

`npm run gen:zh-tw` 需要 Python 3 與 Node.js。它會重新產生繁體對照表 `src/locales/zh-TW.ts`，上游新增的簡體文字才會被轉成繁體。台灣用語的對照在 `scripts/zh-tw/tw_config.py`。

`cargo test --lib` 在 Linux 上需要系統套件（webkit2gtk 等），在 macOS 上不用另外裝。

推上去後執行流程，「revision」從 `1` 開始，版本會變成 `v0.8.1.1`。

### 在自己電腦上編譯（給 Codex 看的，macOS 範例）

不透過 GitHub，在自己電腦上編譯時，用下面指令。

```
npm ci
node scripts/fetch-sing-box.mjs --targets aarch64-apple-darwin,x86_64-apple-darwin
rustup target add aarch64-apple-darwin x86_64-apple-darwin
MAAM_GOOGLE_CLIENT_ID=<用戶端 ID> MAAM_GOOGLE_CLIENT_SECRET=<用戶端密鑰> MAAM_UPDATE_REPO=<你的 GitHub 帳號>/multi-agent-account-manager MAAM_FORK_REVISION=1 npm run tauri -- build --target universal-apple-darwin --bundles app --config src-tauri/tauri.desktop.conf.json
```

沒有設定 `MAAM_UPDATE_REPO` 就編譯的版本不會檢查更新。這是刻意的，避免更新成官方版。沒有設定 `MAAM_GOOGLE_CLIENT_ID` 和 `MAAM_GOOGLE_CLIENT_SECRET` 就編譯的版本沒有內建 Google 登入。

上面這組本機編譯指令是照上游的流程檔整理的，還沒有實際在 Mac 上跑過。

## 已知限制

- 官方安裝檔裡的「社群平台／指紋瀏覽器」是上游沒有公開的付費模組，自己編譯的版本不會有「社群平台／指紋瀏覽器」。
- 安裝檔沒有數位簽章，Windows 和 macOS 都會警告。
- 手機版（Android、iOS）不在這個修改包的範圍。
- Google 帳號同步只有電腦版有。
- 同步是合併的：在一台電腦刪除帳號，不會刪除其他電腦上的帳號；這是原本程式同步的做法，沒有改。
- 內嵌的各家 AI 網頁本身的語言由該網站決定。
- 程式檔名仍是 `multi-agent-account-manager.exe`，Windows 的安裝資料夾仍是 `Diehao`，資料資料夾也沿用上游的。這是刻意保留的，帳號與設定才會留著。
- 介面語言切到簡體中文或 English 時，軟體裡顯示的仍是上游的名稱「叠号」。
- GitHub 的建置流程、macOS 版、對真的 Google 帳號的同步都還沒有實測，請照 `acceptance-checklist.md` 逐項確認。
