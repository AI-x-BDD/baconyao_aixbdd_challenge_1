# 來源與對照

查閱日期：2026-12-27。連結內容可能更新；有出入時以原文為準。

主要來源是 [trunkbaseddevelopment.com](https://trunkbaseddevelopment.com/)（Paul Hammant 等人）。它是實務指南，不是正式規格。

| 頁面 | 本 skill 採用的內容 |
|---|---|
| [Introduction](https://trunkbaseddevelopment.com/) | 定義、小團隊與規模化做法、每 24 小時至少整合一次 |
| [Five-minute overview](https://trunkbaseddevelopment.com/5-min-overview/) | 「距離」、隨時可發布、commit 前先 build |
| [Short-lived feature branches](https://trunkbaseddevelopment.com/short-lived-feature-branches/) | 最多兩天、單一開發者、合併方向、worktree 風險、一個需求多個 PR |
| [Committing straight to the trunk](https://trunkbaseddevelopment.com/committing-straight-to-the-trunk/) | 直接提交的條件、語意衝突只能靠 build 發現、revert |
| [Feature flags](https://trunkbaseddevelopment.com/feature-flags/) | 用抽象取代散落的 if/else、測試開關組合、移除技術債 |
| [Branch by abstraction](https://trunkbaseddevelopment.com/branch-by-abstraction/) | 五個步驟與不適用情況 |
| [Branch for release](https://trunkbaseddevelopment.com/branch-for-release/)、[Release from trunk](https://trunkbaseddevelopment.com/release-from-trunk/) | 發布方式、cherry-pick 方向、從 tag 補開分支 |
| [Observed habits](https://trunkbaseddevelopment.com/observed-habits/) | 不凍結程式碼、薄的垂直切片、本機 build；很小的團隊靠這個習慣可以晚點再建 CI |
| [You're doing it wrong](https://trunkbaseddevelopment.com/youre-doing-it-wrong/) | 常見誤判 |
| [Continuous integration](https://trunkbaseddevelopment.com/continuous-integration/) | 整合前後都要驗證；超過三人的團隊需要 CI |
| [DORA: Trunk-based development](https://dora.dev/capabilities/trunk-based-development/) | 每天至少整合一次、三個以下的活躍分支、幾分鐘內修不好就 revert |

## 來源之間的差異

| 主題 | trunkbaseddevelopment.com | DORA | 本 skill 的選擇 |
|---|---|---|---|
| 分支壽命 | 一兩天，超過兩天有變成長期分支的風險 | 通常不超過幾小時 | 目標是幾小時，上限兩天 |
| release branch 的修改 | 先修 trunk 再 cherry-pick，release branch 不合併回去 | 描述為通常會盡快合併回 trunk | 採前者，避免遺漏修正而再次出現 bug |
| 活躍分支數 | 每位開發者一個 | 整個 repo 三個以下 | 每位開發者一個；三個以下作為整體健康指標 |

## 團隊規模的數字

來源曾以約 15 人作為直接提交與短期分支的分界，但也說明這是在沒有 AI coding agents 的前提下；使用 agents 時應看同時寫入者的數量與 commit 頻率。因此本 skill 依「是否需要把關」判斷，不用人數門檻。

## 本 skill 自行補充的判斷

以下不是來源原文，而是為了讓規則能由 agent 執行：現況檢查指令、「能否在一天內完成」等切片問題、拿不定主意時選短期分支、個人 repo 在本機測試通過後即合併、共用或工作 repo 必須走 PR 並由使用者確認後才合併、沒有測試時的處理、回報格式、接手舊分支的步驟，以及開源與法規情境的說明。
