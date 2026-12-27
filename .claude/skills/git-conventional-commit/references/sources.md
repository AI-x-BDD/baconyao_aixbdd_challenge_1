# 來源與對照

查閱日期：2026-12-27。連結內容可能更新；有出入時以 Conventional Commits 1.0.0 原文為準。

| 來源 | 性質 | 本 skill 採用的內容 |
|---|---|---|
| [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) | **規格** | 格式、`feat`/`fix`、scope、body、footer、破壞性變更；FAQ 的拆分、初期開發、寫錯 type、squash、revert 建議 |
| [SemVer](https://semver.org/) | 規格 | MAJOR/MINOR/PATCH 與 `0.y.z` 的意義 |
| [Angular commit guidelines](https://github.com/angular/angular/blob/main/contributing-docs/commit-message-guidelines.md) | 專案慣例 | 多數 type 的定義、祈使語氣、body 說明原因 |
| [commitlint config-conventional](https://github.com/conventional-changelog/commitlint/tree/master/%40commitlint/config-conventional) | 工具預設 | type 清單、小寫、不加句點、100 字元上限 |

## 容易誤認為規格的慣例

| 說法 | 實際情況 |
|---|---|
| 只能用固定的 type 清單 | 規格只規範 `feat` 與 `fix`，其他 type 都可自訂 |
| type 一定要小寫 | 規格不分大小寫，只建議保持一致；小寫是 commitlint 的規則 |
| 標題有長度上限 | 規格沒有；100 字元是 commitlint 的預設 |
| 一定要寫 body | 規格為選填；Angular 才要求（`docs` 除外） |
| 破壞性變更一定要寫 footer | 使用 `!` 時可以省略 footer |

## 本 skill 自行補充的判斷

以下不是來源原文，而是為了讓規則能實際執行：拆分 commit 的檢查問題、type 的判斷順序、`style` 與 `chore` 的用途說明、`!` 與 footer 並用的時機、只 stage 相關檔案、改寫已推送歷史前先徵求同意，以及 merge commit 的處理。
