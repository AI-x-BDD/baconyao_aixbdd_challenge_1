import contextlib
import io
import threading
import unittest
import urllib.error
import urllib.request
from pathlib import Path
from unittest import mock

from exam_simulator.cli import main
from exam_simulator.server import make_server

BANK = {
    "title": "A & B 測驗",
    "durationMinutes": 10,
    "passPercent": 60,
    "questions": [
        {"id": "q1", "type": "multiple", "text": "<b> 是什麼？", "options": ["<script>", "粗體"],
         "answer": [1], "explanation": "機密解析"},
    ],
}


class ServerTest(unittest.TestCase):
    def setUp(self):
        server = make_server(BANK)
        thread = threading.Thread(target=server.serve_forever, args=(0.01,))
        thread.start()
        self.addCleanup(server.server_close)
        self.addCleanup(thread.join)
        self.addCleanup(server.shutdown)
        self.assertEqual(server.server_address[0], "127.0.0.1")
        self.url = f"http://127.0.0.1:{server.server_port}"

    def test_shows_exam_info_and_first_question(self):
        with urllib.request.urlopen(self.url + "/") as response:
            page = response.read().decode()
        self.assertIn("A &amp; B 測驗", page)
        self.assertIn("共 1 題，考試時間 10 分鐘，及格標準 60%", page)
        self.assertIn("第 1 題（複選）", page)
        self.assertIn("&lt;b&gt; 是什麼？", page)
        self.assertIn("<li>&lt;script&gt;</li>", page)

    def test_page_does_not_reveal_the_explanation(self):
        with urllib.request.urlopen(self.url + "/") as response:
            self.assertNotIn("機密解析", response.read().decode())

    def test_unknown_path_is_404(self):
        with self.assertRaises(urllib.error.HTTPError) as caught:
            urllib.request.urlopen(self.url + "/nope")
        self.assertEqual(caught.exception.code, 404)
        caught.exception.close()


class CliTest(unittest.TestCase):
    def test_bad_bank_prints_errors_and_fails(self):
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            self.assertEqual(main(["no-such-file.json"]), 1)
        self.assertIn("no-such-file.json 有 1 個問題", stderr.getvalue())

    def test_ctrl_c_exits_cleanly_even_while_the_browser_opens(self):
        sample = Path(__file__).parent.parent / "questions" / "lpic1-101.json"
        with mock.patch("webbrowser.open", side_effect=KeyboardInterrupt), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(main([str(sample)]), 0)


if __name__ == "__main__":
    unittest.main()
