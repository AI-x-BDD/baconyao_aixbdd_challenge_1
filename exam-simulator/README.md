# Exam Simulator

在本機練習選擇題考試的 macOS App。題目、考試時間與及格標準都來自你自己的 JSON 題庫，所以不限於特定考試。以 Rust 和 [gpui-kit](https://github.com/longbridge/gpui-kit) 開發。

## 使用

第一次要先打包 App，需要 macOS 15 以上、Xcode Command Line Tools 和 [Rust](https://rustup.rs/) 1.100 以上：

```sh
./package-macos.sh
```

完成後，雙擊 `dist/Exam Simulator.app` 就能開啟，之後不必再用終端機。也可以把它拖到「應用程式」資料夾。

按 **Import JSON…** 選擇題庫。可以先用 `questions/lpic1-101.json` 試試看。題庫沒有問題時，可以調整考試時間（預設為題庫的 `durationMinutes`），再按 **Start exam** 開始倒數和作答；前後切換題目時會保留答案。

開始前打開 **Shuffle questions and options**，每次考試都會重新打亂題目和選項的順序，檢討和 PDF 也會依照這次的順序。預設關閉。

不確定的題目可以勾選 **Flag for review**。隨時按 **Overview** 查看哪些題目未作答或已標記，點題號就能跳回該題。

在總覽按 **Submit** 交卷，確認後就不能再改答案，並顯示答對率和是否及格。時間到會自動交卷。複選題要全對才算答對，未作答算錯。交卷後會逐題列出你的答案、正確答案和解析，按 **Export PDF…** 可以存成檔案。關閉 App 就是結束考試，沒有匯出的紀錄不會保留。

右上角的 **Settings** 可以隨時調整字體大小、外觀（跟隨系統、淺色、深色）和介面語言（預設英文，可選繁體中文），考試中也能使用，而且會記住你的選擇。語言只改變操作介面和 PDF 的標示，題庫內容一律照 JSON 原文顯示。

App 沒有以 Apple 開發者帳號簽署，把它直接傳到別台 Mac 時可能會被系統擋下；請在那台 Mac 上自行打包。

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
      "answer": [2],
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
| `answer` | 是 | 正確選項的編號，**第一個選項是 1**；單選也要用陣列，例如 `[2]` |
| `topic` | 否 | 所屬主題 |
| `explanation` | 否 | 解析；請寫出選項內容，不要寫「第 2 個選項」，因為順序可能會打亂 |

格式有錯時，主控台會一次列出所有問題的位置，例如：

```
2 problems in my-bank.json
durationMinutes must be a whole number greater than 0
Question 5: answer must use numbers from 1 to 4 (the first option is 1)
```

## 範例題庫

`questions/lpic1-101.json` 的 10 題是依 [LPIC-1 101 考試大綱](https://www.lpi.org/our-certifications/exam-101-objectives/)自行編寫的練習題，不是真實考題，也與 LPI 無關。`passPercent` 是練習用的設定，不是 LPI 的及格標準。

請不要提交真實考題或受保密條款限制的題庫。

## 測試

```sh
cargo test
```
