"""命令列入口。"""

import argparse
import sys
import webbrowser

from exam_simulator.bank import BankError, load_bank
from exam_simulator.server import make_server


def main(argv=None):
    parser = argparse.ArgumentParser(prog="exam-simulator", description="在本機練習選擇題考試")
    parser.add_argument("bank", help="JSON 題庫的路徑")
    args = parser.parse_args(argv)

    try:
        bank = load_bank(args.bank)
    except BankError as e:
        print(f"題庫 {args.bank} 有 {len(e.errors)} 個問題：", file=sys.stderr)
        for error in e.errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    with make_server(bank) as server:
        url = f"http://127.0.0.1:{server.server_port}/"
        print(f"考試頁面：{url}\n按 Ctrl+C 結束", flush=True)
        try:
            webbrowser.open(url)
            server.serve_forever()
        except KeyboardInterrupt:
            print()
    return 0
