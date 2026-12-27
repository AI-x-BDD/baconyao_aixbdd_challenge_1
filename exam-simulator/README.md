# Exam Simulator

在本機練習選擇題考試的模擬環境。題目、考試時間與及格標準都來自 JSON 題庫，所以不限於特定考試。

> 開發中：目前可以載入並檢查題庫，顯示考試資訊和第一題。還不能作答。

## 使用

需要 [uv](https://docs.astral.sh/uv/)。在 `exam-simulator/` 目錄執行：

```sh
uv run exam-simulator questions/lpic1-101.json
```

瀏覽器會自動開啟考試頁面；按 `Ctrl+C` 結束。頁面只能從這台電腦連線。

## 題庫格式

檔案使用 UTF-8 編碼的 JSON：

```json
{
  "title": "範例測驗",
  "durationMinutes": 30,
  "passPercent": 60,
  "questions": [
    {
      "id": "q1",
      "topic": "文法",
      "type": "single",
      "text": "She ___ to school every day.",
      "options": ["go", "goes", "going"],
      "answer": [1],
      "explanation": "主詞是第三人稱單數，現在式動詞加 es。"
    }
  ]
}
```

| 欄位 | 必填 | 說明 |
|---|---|---|
| `title` | 是 | 考試名稱 |
| `durationMinutes` | 是 | 考試時間，大於 0 的整數（分鐘） |
| `passPercent` | 是 | 及格的答對率，0 到 100 |
| `questions` | 是 | 至少一題 |

每一題：

| 欄位 | 必填 | 說明 |
|---|---|---|
| `id` | 是 | 不可重複的代號 |
| `type` | 是 | `single`（單選）或 `multiple`（複選） |
| `text` | 是 | 題目；換行寫成 `\n` |
| `options` | 是 | 至少兩個選項 |
| `answer` | 是 | 正確選項的編號，**從 0 開始**；單選也要用陣列，例如 `[1]` |
| `topic` | 否 | 所屬主題 |
| `explanation` | 否 | 解析 |

格式有錯時，程式會列出所有問題的位置，例如：

```
題庫 my-bank.json 有 2 個問題：
  - durationMinutes 必須是大於 0 的整數
  - 第 5 題：answer 的編號必須在 0 到 3 之間（第一個選項是 0）
```

## 範例題庫

`questions/lpic1-101.json` 的 10 題是依 [LPIC-1 101 考試大綱](https://www.lpi.org/our-certifications/exam-101-objectives/)自行編寫的練習題，不是真實考題，也與 LPI 無關。`passPercent` 是練習用的設定，不是 LPI 的及格標準。

請不要提交真實考題或受保密條款限制的題庫。

## 測試

```sh
uv run python -m unittest
```
