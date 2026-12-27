"""載入並檢查 JSON 題庫。"""

import json
from pathlib import Path


class BankError(Exception):
    """題庫無法使用；errors 列出所有找到的問題。"""

    def __init__(self, errors):
        super().__init__("\n".join(errors))
        self.errors = errors


def load_bank(path):
    try:
        bank = json.loads(Path(path).read_text(encoding="utf-8-sig"))
    except OSError as e:
        raise BankError([f"無法讀取檔案：{e.strerror}"]) from e
    except UnicodeDecodeError as e:
        raise BankError(["檔案必須使用 UTF-8 編碼"]) from e
    except json.JSONDecodeError as e:
        raise BankError([f"第 {e.lineno} 行第 {e.colno} 個字元附近不是正確的 JSON：{e.msg}"]) from e

    errors = _check_bank(bank)
    if errors:
        raise BankError(errors)
    return bank


def _is_text(value):
    return isinstance(value, str) and value.strip() != ""


def _is_number(value, kinds=(int, float)):
    # bool 是 int 的子類別，要另外排除
    return isinstance(value, kinds) and not isinstance(value, bool)


def _check_bank(bank):
    if not isinstance(bank, dict):
        return ["最外層必須是物件 { ... }"]

    errors = []
    if not _is_text(bank.get("title")):
        errors.append("title 必須是文字，而且不可空白")
    if not _is_number(bank.get("durationMinutes"), int) or bank["durationMinutes"] <= 0:
        errors.append("durationMinutes 必須是大於 0 的整數")
    if not _is_number(bank.get("passPercent")) or not 0 <= bank["passPercent"] <= 100:
        errors.append("passPercent 必須是 0 到 100 的數字")

    questions = bank.get("questions")
    if not isinstance(questions, list) or not questions:
        return errors + ["questions 必須是陣列，而且至少有一題"]

    first_use = {}
    for number, question in enumerate(questions, 1):
        errors += [f"第 {number} 題：{e}" for e in _check_question(question)]
        if isinstance(question, dict) and _is_text(question.get("id")):
            first = first_use.setdefault(question["id"], number)
            if first != number:
                errors.append(f"第 {number} 題：id「{question['id']}」與第 {first} 題重複")
    return errors


def _check_question(question):
    if not isinstance(question, dict):
        return ["必須是物件 { ... }"]

    errors = [f"{field} 必須是文字，而且不可空白" for field in ("id", "text") if not _is_text(question.get(field))]
    errors += [
        f"{field} 必須是文字"
        for field in ("topic", "explanation")
        if field in question and not isinstance(question[field], str)
    ]
    if question.get("type") not in ("single", "multiple"):
        errors.append('type 必須是 "single"（單選）或 "multiple"（複選）')

    options = question.get("options")
    if not isinstance(options, list) or len(options) < 2 or not all(map(_is_text, options)):
        return errors + ["options 必須是至少兩個選項的陣列，而且每個選項都是文字"]

    answer = question.get("answer")
    if not isinstance(answer, list) or not answer or not all(_is_number(i, int) for i in answer):
        errors.append("answer 必須是選項編號的陣列，例如 [0]")
    elif not all(0 <= i < len(options) for i in answer):
        errors.append(f"answer 的編號必須在 0 到 {len(options) - 1} 之間（第一個選項是 0）")
    elif len(set(answer)) != len(answer):
        errors.append("answer 的編號不可重複")
    elif question.get("type") == "single" and len(answer) != 1:
        errors.append("單選題的 answer 只能有一個編號")
    return errors
