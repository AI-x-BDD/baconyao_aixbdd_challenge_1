"""以本機網頁顯示考試。"""

from html import escape
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PAGE = """<!doctype html>
<html lang="zh-Hant">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
body {{ max-width: 48rem; margin: 2rem auto; padding: 0 1rem; font: 1rem/1.6 system-ui, sans-serif; }}
header {{ border-bottom: 1px solid; margin-bottom: 1.5rem; }}
h1 {{ font-size: 1.5rem; }}
h2 {{ font-size: 1.125rem; }}
.text, li {{ white-space: pre-wrap; overflow-wrap: anywhere; }}
li {{ margin: .5rem 0; }}
</style>
</head>
<body>
<header>
<h1>{title}</h1>
<p>共 {count} 題，考試時間 {minutes} 分鐘，及格標準 {pass_percent}%</p>
</header>
<main>
<h2>第 1 題（{kind}）</h2>
<p class="text">{text}</p>
<ol type="A">
{options}
</ol>
</main>
</body>
</html>
"""


def render_page(bank):
    question = bank["questions"][0]
    return PAGE.format(
        title=escape(bank["title"]),
        count=len(bank["questions"]),
        minutes=bank["durationMinutes"],
        pass_percent=bank["passPercent"],
        kind="單選" if question["type"] == "single" else "複選",
        text=escape(question["text"]),
        options="\n".join(f"<li>{escape(option)}</li>" for option in question["options"]),
    )


def make_server(bank):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path != "/":
                self.send_error(404)
                return
            body = render_page(bank).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    # 只綁定 127.0.0.1，其他電腦無法連線；port 0 表示由系統挑選可用的 port
    return ThreadingHTTPServer(("127.0.0.1", 0), Handler)
