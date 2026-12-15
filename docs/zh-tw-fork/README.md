# 疊號繁體中文版：建置與安裝步驟

## 這個版本改了什麼

- 加入繁體中文介面，包含系統匣選單與系統通知。
- 拿掉「AI 交流群」與「Token 贊助」的入口與圖片。
- 雲端同步多一個「Google 雲端硬碟」。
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
4. 按「Run workflow」。
5. 分支選 `zh-tw`。
6. 在「revision」填 `1`。
7. 再按綠色的「Run workflow」。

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

1. 先在目前的疊號做一份備份。
2. 開「多端加密同步」→「加密備份檔案」。
3. 匯出一份 .maam 檔。
4. 口令自己記好。

### Windows 安裝

1. 先完全結束疊號：在系統匣圖示按右鍵 →「結束疊號」。
2. 執行下載的 `-setup.exe`。
   安裝檔沒有數位簽章，Windows 會跳出 SmartScreen 警告：按「其他資訊」，再按「仍要執行」。

它會直接裝在原本的位置，帳號與設定都會留著，資料資料夾跟官方版是同一個。

如果電腦上原本裝的是「官方版加上繁體補丁」的版本，裝新的安裝檔就會整個換掉，不用先移除。

### macOS 安裝

需要 macOS 14 以上。

1. 打開 `.dmg`。
2. 把 App 拖到「應用程式」。
   App 的檔名是簡體的「叠号」。這是刻意保留的，改名會讓系統把它當成另一個軟體。
3. 開啟 App。因為沒有 Apple 簽章，第一次開啟會被擋下來。
4. 到「系統設定」→「隱私權與安全性」，往下找到被擋下的提示，按「強制打開」。

macOS 版的安裝還沒有實際測過。如果系統顯示 App「已損毀」，在「終端機」執行下面的指令，再開一次：

```
xattr -cr /Applications/叠号.app
```

### 裝好後確認

1. 開疊號。
2. 到設定的「一般」→「介面語言」。
3. 確認是「繁體中文」。

Windows 顯示語言是繁體中文，而且之前沒有另外選過語言時，會自動選繁體中文。

## 之後要更新時怎麼做

只改 fork 自己的東西時，照下面做。

1. 把修改提交到 `zh-tw` 分支並推上去。
2. 到「Actions」執行一次「Release (zh-TW fork)」。
3. 「revision」填下一個數字，例如 `2` 或 `3`。
4. 已安裝的疊號在設定的「檢查更新」會找到新版，可以直接更新。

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
2. 「Google 雲端硬碟」分頁還在。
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
MAAM_UPDATE_REPO=<你的 GitHub 帳號>/multi-agent-account-manager MAAM_FORK_REVISION=1 npm run tauri -- build --target universal-apple-darwin --bundles app --config src-tauri/tauri.desktop.conf.json
```

沒有設定 `MAAM_UPDATE_REPO` 就編譯的版本不會檢查更新。這是刻意的，避免更新成官方版。

上面這組本機編譯指令是照上游的流程檔整理的，還沒有實際在 Mac 上跑過。

## 已知限制

- 官方安裝檔裡的「社群平台／指紋瀏覽器」是上游沒有公開的付費模組，自己編譯的版本不會有「社群平台／指紋瀏覽器」。
- 安裝檔沒有數位簽章，Windows 和 macOS 都會警告。
- 手機版（Android、iOS）不在這個修改包的範圍。
- Google 雲端硬碟同步只有電腦版有。
- 內嵌的各家 AI 網頁本身的語言由該網站決定。
- 安裝程式、開始功能表的捷徑與 App 檔名仍是簡體「叠号」（刻意保留，改名會讓系統把它當成另一個軟體）。介面語言是繁體中文時，視窗名稱會顯示「疊號」。
- GitHub 的建置流程、macOS 版、對真的 Google 帳號的同步都還沒有實測，請照 `acceptance-checklist.md` 逐項確認。
