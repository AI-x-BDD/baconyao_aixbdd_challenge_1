# baconyao 的 AI x BDD 道館挑戰：三支 Skills，一個考試模擬器

> 先想清楚要做什麼，再用小步整合，最後留下看得懂的 commit。

這個 repo 有兩個部分：三支可以組合使用的開發流程 skills，以及實際用它們開發的專案 [Exam Simulator](exam-simulator/)，一個在本機練習選擇題考試的模擬環境。

## 三支 Skills

| 順序 | Skill | 解決的問題 | 主要來源 |
|---|---|---|---|
| 1 | [`double-diamond-principle`](.claude/skills/double-diamond-principle/SKILL.md) | 還沒釐清問題就開始寫程式 | [Design Council](https://www.designcouncil.org.uk/resources/the-double-diamond/) |
| 2 | [`git-conventional-commit`](.claude/skills/git-conventional-commit/SKILL.md) | commit 混雜多個意圖，看不出改了什麼 | [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) |
| 3 | [`trunk-based-development`](.claude/skills/trunk-based-development/SKILL.md) | 分支活太久，合併時才發現問題 | [trunkbaseddevelopment.com](https://trunkbaseddevelopment.com/) |

每支 skill 都附有 `references/sources.md`，列出資料來源、來源之間的差異，以及哪些規則是自行補充的判斷。

**驗證狀態**：驗證中。三支都用在 Exam Simulator 的第一版，該版本因需求重新釐清而撤銷，目前用同樣流程重新開發；`evals/` 裡的測試題還沒執行。

### 設計想法

- **證據和假設分開**：AI 無法真的訪談使用者，所以 `double-diamond-principle` 要求標明哪些是已知、哪些是推測，不准編造使用者研究。
- **規格和慣例分開**：「type 一定要小寫」其實是工具的慣例，不是 Conventional Commits 的規定，`git-conventional-commit` 會把兩者分清楚。
- **流程深度看風險**：改錯字直接做，新產品才走完整流程。
- **本機測試就是關卡**：與最新的 `main` 同步，完整測試通過就合併，不讓分支等待。

### 使用方式

把需要的 skill 資料夾複製到自己專案的 `.claude/skills/`（Claude Code）或 `.agents/skills/`（Codex 等）。每次開發一個功能前，依序啟用：

```
/double-diamond-principle
/git-conventional-commit
/trunk-based-development
請幫我開發 <這次的功能>
```

## 實戰專案：Exam Simulator

用自己的 JSON 題庫，在本機練習計時的選擇題考試，不限於特定考試。以 Rust 和 [gpui-kit](https://github.com/longbridge/gpui-kit) 開發的 macOS App，雙擊就能開啟。

打包方式和題庫格式請看 [exam-simulator/README.md](exam-simulator/README.md)。

**進度**

- [x] 1. 雙擊啟動與考前主控台：匯入 JSON，顯示考試資訊或錯誤位置
- [x] 2. 開始考試與作答（單選、複選、前後切換）
- [x] 3. 交卷與成績（複選題全對才給分）
- [x] 4. 考試時間（可調整、倒數、時間到自動交卷）
- [x] 5. 標記與交卷前總覽
- [x] 6. 考後檢討與匯出 PDF
- [x] 7. 顯示設定（字體大小、淺色／深色／跟隨系統、介面語言：預設英文，可選繁體中文）
- [x] 8. 隨機排序題目和選項（預設關閉）

第一版曾用 Python 開發，以指令匯入題庫；確認需要的是考前主控台後撤銷重做，過程保留在 [commit 紀錄](https://github.com/AI-x-BDD/baconyao_aixbdd_challenge_1/commits/main)。

## 結構說明

| 路徑 | 內容 |
|---|---|
| `.claude/skills/` | Claude Code 格式的 skills |
| `.agents/skills/` | Codex／.agents 格式的 skills，內容與上面三支相同 |
| `exam-simulator/` | 實戰專案 |
| `VERSION` | template 版本 |

`.claude/skills/skill-creator/` 是 [Anthropic 官方的 skill](https://github.com/anthropics/skills)，用來製作上面三支 skills，不是本 repo 的作品；授權見該資料夾的 `LICENSE.txt`。

## 道館作業

本 repo 用於繳交《AI x BDD》課程的道館「立刻組合三支很有幫助的 Skills - git/TBD/雙菱形流程」。

## 交流

這些 skills 歡迎直接取用，或依你的專案調整。使用上有問題或改進建議，歡迎開 issue 討論。

---

## 官方宣告（以下區塊請保留）

本 repo 為[水球軟體學院](https://world.waterballsa.tw)《AI x BDD：規格驅動全自動化開發術》課程的學員產出，用於公告課程中道館作業的展示，並依[官方 Template](https://github.com/AI-x-BDD/aixbdd-skill-homework-template) 建立。

《AI x BDD：規格驅動全自動化開發術》課程四大特色：

1. **【軟工方法論＋結果導向】**
   只談 AI coding 不談軟工方法論，是不學無術！課程中強調結果導向的開發方法：只要訂好驗收標準，就可以 One-Shot 開發到位！
2. **【最完整的 SDD 概念與實作】**
   市面上最完整的 SDD 課程，一次教你 Skills、SDD、TDD、BDD 的知識與實踐，輕鬆實踐高效可靠全自動開發。
3. **【企業級實戰導入】**
   用企業級實踐導入高規格，不只學會工具，更知道如何舉一反三完全客製化企業專案需求。
4. **【課程教學方式與物超所值】**
   這是一堂理論、實務跟實戰三者兼具的 SDD 線上課程，用工作坊級別的學習體驗，不是只是教概念，而是直接帶著做！

[了解更多課程內容說明](https://waterballs.tw/Ghl6O)

## 開源專案：AI x BDD

水球老師把這套 AI x BDD 的方法論做成開源 pipeline skill：把產品迭代寫成 Gherkin，再一路帶到 RED → GREEN → REFACTOR。

覺得有幫助，歡迎給它一顆 Star：

[![Star Waterball-Software-Academy/aixbdd](https://img.shields.io/github/stars/Waterball-Software-Academy/aixbdd?style=social)](https://github.com/Waterball-Software-Academy/aixbdd)

## 相關問題洽詢管道

1. [水球軟體學院 LINE 官方帳號](https://lin.ee/STIsOLZ)
2. 客服信箱：[support@waterballsa.tw](mailto:support@waterballsa.tw)
3. [水球軟體學院（社群）Discord](https://discord.gg/Ymjz7NmZXn)

---

© 2026 水球球特務有限公司版權所有，侵害必究。
