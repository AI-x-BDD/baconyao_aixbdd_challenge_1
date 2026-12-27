import json
import tempfile
import unittest
from pathlib import Path

from exam_simulator.bank import BankError, load_bank

SAMPLE = Path(__file__).parent.parent / "questions" / "lpic1-101.json"


def valid_bank():
    return {
        "title": "測驗",
        "durationMinutes": 10,
        "passPercent": 60,
        "questions": [
            {"id": "q1", "type": "single", "text": "一？", "options": ["甲", "乙"], "answer": [0]},
            {"id": "q2", "type": "multiple", "text": "二？", "options": ["甲", "乙", "丙"], "answer": [0, 2]},
        ],
    }


class LoadBankTest(unittest.TestCase):
    def load(self, content):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "bank.json"
            path.write_bytes(content if isinstance(content, bytes) else json.dumps(content).encode())
            return load_bank(path)

    def errors(self, content):
        with self.assertRaises(BankError) as caught:
            self.load(content)
        return caught.exception.errors

    def test_sample_bank_is_valid(self):
        self.assertEqual(len(load_bank(SAMPLE)["questions"]), 10)

    def test_valid_bank_with_or_without_bom(self):
        bank = valid_bank()
        self.assertEqual(self.load(bank), bank)
        self.assertEqual(self.load(b"\xef\xbb\xbf" + json.dumps(bank).encode()), bank)

    def test_unreadable_files(self):
        with self.assertRaisesRegex(BankError, "無法讀取檔案"):
            load_bank("no-such-file.json")
        self.assertIn("UTF-8", self.errors(b'"\xff"')[0])
        self.assertIn("第 2 行", self.errors(b'{\n"title" "x"}')[0])

    def test_top_level_fields(self):
        self.assertIn("最外層", self.errors([])[0])
        for field, bad in [
            ("title", " "), ("durationMinutes", 0), ("durationMinutes", True), ("durationMinutes", 1.5),
            ("passPercent", 101), ("passPercent", "60"), ("questions", []), ("questions", None),
        ]:
            with self.subTest(field=field, bad=bad):
                errors = self.errors(valid_bank() | {field: bad})
                self.assertEqual(len(errors), 1)
                self.assertIn(field, errors[0])

    def test_question_errors_name_the_question_and_field(self):
        for field, bad in [
            ("id", ""), ("text", None), ("type", "fill"), ("type", []), ("topic", 5), ("explanation", None),
            ("options", ["甲"]), ("options", ["甲", 2]),
            ("answer", 0), ("answer", []), ("answer", [3]), ("answer", [-1]), ("answer", [True]), ("answer", [0, 0]),
        ]:
            with self.subTest(field=field, bad=bad):
                bank = valid_bank()
                bank["questions"][1][field] = bad
                errors = self.errors(bank)
                self.assertEqual(len(errors), 1)
                self.assertRegex(errors[0], f"^第 2 題：.*{field}")

    def test_single_choice_needs_exactly_one_answer(self):
        bank = valid_bank()
        bank["questions"][0]["answer"] = [0, 1]
        self.assertEqual(self.errors(bank), ["第 1 題：單選題的 answer 只能有一個編號"])

    def test_duplicate_id(self):
        bank = valid_bank()
        bank["questions"][1]["id"] = "q1"
        self.assertEqual(self.errors(bank), ["第 2 題：id「q1」與第 1 題重複"])

    def test_reports_every_error_at_once(self):
        bank = valid_bank()
        del bank["title"], bank["questions"][0]["text"], bank["questions"][1]["answer"]
        self.assertEqual(len(self.errors(bank)), 3)


if __name__ == "__main__":
    unittest.main()
