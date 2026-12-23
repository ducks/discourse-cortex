"""Run a matched seed against the private, disposable Discourse fixture."""
import argparse
import json
import os
import subprocess
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import live

binary = live.root / "target/debug/cortex-society"
out = live.root / "evidence-private/society.json"


def credentials(write):
    cfg = live.env(category="society", write=write)
    cfg.pop("CORTEX_TRACE")
    return cfg


def run(progress):
    live.fixture("society")
    live.site.update(json.loads((live.root / "evidence-private/site.json").read_text()))
    data = None
    with subprocess.Popen([binary, "--publish", "--stream"], env=credentials(True),
                          stdout=subprocess.PIPE, text=True) as process:
        for line in process.stdout:
            message = json.loads(line)
            if "round" in message:
                progress.append(message["round"])
            else:
                data = message
    if process.returncode or not data or data["rounds"] != progress:
        raise SystemExit("Incomplete simulation")
    out.write_text(json.dumps(data))
    replay = subprocess.check_output([binary, "--verify", out], env=credentials(False), timeout=600)
    if json.loads(replay) != data or any(r["topic"] is None for r in data["rounds"]):
        raise SystemExit("Forum replay diverged")
    print("Verified every round and replayed the published seed", flush=True)
    return data


def serve(progress, completed):
    page = (live.root / "evidence-private/society-live.html").read_bytes()

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.headers.get("Host") != "127.0.0.1:4597":
                return self.send_error(403)
            if self.path == "/":
                content, mime = page, "text/html"
            elif self.path == "/state":
                content = json.dumps({"rounds":progress, "report":completed.get("report")}).encode()
                mime = "application/json"
            else:
                return self.send_error(404)
            self.send_response(200)
            self.send_header("Content-Type", mime + "; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(content)))
            self.end_headers()
            self.wfile.write(content)

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 4597), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    print("Watch at http://127.0.0.1:4597/", flush=True)
    return server


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true")
    args = parser.parse_args()
    if os.environ.get("CORTEX_DISPOSABLE_ORIGIN") != live.base.rstrip("/"):
        raise SystemExit("Set the disposable fixture origin")
    progress, completed = [], {}
    server = serve(progress, completed) if args.live else None
    try:
        completed["report"] = run(progress)
        if server:
            print("Replay available until Ctrl-C", flush=True)
            threading.Event().wait()
    except KeyboardInterrupt:
        if not completed:
            raise SystemExit("Experiment interrupted")
    finally:
        if server:
            server.shutdown()
            server.server_close()
