---
name: git-conventional-commit
description: 依 Conventional Commits 1.0.0 拆分變更、選擇 type、撰寫與檢查 git commit message，並標示破壞性變更。只要使用者要 commit、提交變更、寫或修改 commit message、拆 commit、決定 squash merge 標題、revert，或從 commits 判斷 SemVer 版號，就使用本 skill，即使沒有提到「Conventional Commits」。開發功能且過程中會產生 commit 時也要使用。
---

# Git Conventional Commit（慣例式提交）

目標：讓每個 commit 只表達一個意圖，而且人和工具（changelog、版號計算）都能從 message 讀懂它。

> 驗證狀態：已在 Exam Simulator 的 8 個功能中使用；`evals/` 的測試案例尚未執行。

## 格式

```
<type>[(scope)][!]: <description>

[body]

[footer(s)]
```

## 步驟

### 1. 先看專案自己的規定

查看 commitlint 設定、`CONTRIBUTING.md`、agent 指示檔與最近的 `git log`。專案若限定 type、scope、語言或長度，以專案為準；規格本來就允許團隊自訂 type。若專案明確採用另一套 commit 格式，先告訴使用者有衝突，不要自行混用。

### 2. 看實際 diff，再決定怎麼拆

執行 `git status`、`git diff`、`git diff --staged`。message 要描述 diff 真正做的事，不是原本打算做的事。

若一批變更符合多個 type，盡量拆成多個 commit。判斷方式：

- 能不能單獨 revert 其中一部分，而另一部分仍然合理？能，就拆開。
- description 是否需要「和／and」才能說完？多半該拆。
- 功能與它自己的測試屬於同一個意圖，放在同一個 commit；順手修的 typo、無關的重構或格式調整則分開。

只 stage 屬於這個 commit 的檔案或區塊，避免用 `git add -A` 夾帶無關變更。使用者原本就有、與本次任務無關的修改，保持原狀並告知。

### 3. 選 type

依序判斷，先符合者優先：

1. 新增使用者或呼叫端可用的能力 → `feat`（規格強制）
2. 修正錯誤行為 → `fix`（規格強制）
3. 其他情況選最貼切者：

| type | 用途 |
|---|---|
| `perf` | 改善效能 |
| `refactor` | 改結構，不加功能也不修 bug |
| `test` | 只新增或修正測試 |
| `docs` | 只改文件 |
| `style` | 只改排版，不影響程式意義 |
| `build` | 建置系統或外部相依套件 |
| `ci` | CI 設定與腳本 |
| `revert` | 還原先前的 commit |
| `chore` | 以上都不適用的雜務 |

`feat` 和 `fix` 會影響版號，不要為了讓工作看起來重要而用 `feat`，也不要把行為改變藏在 `refactor` 或 `chore`。

### 4. 判斷是否為破壞性變更

問：現有的使用者或呼叫端不做任何修改，升級後會不會壞？檢查公開 API、CLI 參數與輸出、設定檔、資料格式、環境變數、預設行為，以及最低執行版本。

會壞就要標示。任何 type 都可能是破壞性變更。規格允許擇一：

- `!` 緊接在 `:` 之前，例如 `feat(api)!: ...`；description 必須說明破壞了什麼。
- footer 寫 `BREAKING CHANGE: <說明>`，必須全大寫。`BREAKING-CHANGE` 同義。

需要遷移步驟時兩者並用：`!` 讓人在 log 一眼看到，footer 說明怎麼遷移。

### 5. 寫 message

規格的硬性規定：

- type 必填，後面依序是可省略的 scope、可省略的 `!`，再接**冒號與一個空格**。
- scope 是描述程式碼區域的名詞，放在括號內，例如 `fix(parser):`。
- description 必填，緊接在冒號與空格之後。
- body 與 description 之間空一行；footer 與前文之間空一行。
- footer 格式為 `Token: value` 或 `Token #value`。Token 以 `-` 取代空格（如 `Reviewed-by`），唯一例外是 `BREAKING CHANGE`。

預設風格（來自 Angular 與 commitlint，**不是規格要求**，專案另有慣例時讓步）：

- type 小寫；英文 description 用祈使語氣、首字小寫、結尾不加句點。
- 標題不超過 100 字元，越短越好。
- body 寫**為什麼**要改、與先前行為的差異；diff 已經說明的事不必重複。小變更可以沒有 body。

description 的語言沿用專案既有 log。type 與 footer token 保持英文，因為工具要解析。

### 6. 提交並核對

使用者要求提交時才執行 commit；只要求 message 時，就只給 message。多行 message 用檔案或 heredoc 傳入，避免換行遺失。

提交後用 `git log -1 --stat --format=fuller` 核對內容和檔案範圍，再回報實際使用的 commit message。

## 範例

拆分前：同時加入 CSV 匯出、修正日期排序、改 README 錯字。

```
fix(list): sort expenses by date instead of insertion order
```
```
feat(export): add CSV export for monthly expenses
```
```
docs: correct install command in README
```

破壞性變更：

```
feat(storage)!: store amounts as integer cents

Floating-point amounts caused rounding errors in monthly totals.

BREAKING CHANGE: existing data files store decimal amounts and can no
longer be read. Run `expense migrate` once after upgrading.
```

## 特殊情況

- **revert**：規格沒有定義行為。建議用 `revert: <原因或原標題>`，footer 寫 `Refs: <SHA>`，並在 body 說明原因。
- **初期開發**：照樣使用，把專案當作已經發布。
- **寫錯 type**：尚未合併或發布前可修正歷史。已推送的 commit 若要改寫，先取得使用者同意，因為會影響其他協作者。已發布就不改寫，依發布工具的方式補救。
- **squash merge**：合併後只留下一則 message，所以要讓最終標題符合規格；過程中的 commit 不必每則都完美。其中若有破壞性變更，最終 message 必須保留標示。
- **merge commit**：規格沒有特別說明，沿用專案與 git 的預設即可。

## 對應 SemVer

| commit | 版號 |
|---|---|
| 任何 type 帶破壞性變更 | MAJOR |
| `feat` | MINOR |
| `fix` | PATCH |
| 其他 type | 規格不隱含版號影響 |

一次發布含多個 commits 時，取影響最大的一個。`0.y.z` 屬於初期開發，SemVer 允許隨時變動，依專案或發布工具的規則處理。

## 不適用時

專案不用這套慣例，且使用者沒有要求導入時，不要強加。這套格式也不能取代好的拆分：格式正確但混雜多個意圖的 commit，仍然不合格。

需要核對出處，或使用者質疑某條規則時，讀 [references/sources.md](references/sources.md)。
