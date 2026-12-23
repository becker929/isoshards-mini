#!/usr/bin/env python3
"""Isoshards Mini server: the game, the video page and a read-only /progress/ page.

Binds to localhost only.
"""
import functools
import html
import http.server
import io
import json
import os
import re
import subprocess
import sys
import time

BIND_HOST = os.environ.get("HOST", "127.0.0.1")
PORT = int(sys.argv[1] if len(sys.argv) > 1 else os.environ.get("PORT", "8086"))
BASE_DIR = os.path.dirname(os.path.abspath(__file__))
NEXT_DIR = os.path.join(BASE_DIR, "local", "next")  # a link to a working copy, to try before it goes live
GAMES_DIR = os.path.join(BASE_DIR, "local", "games", "here")  # games played on this server
ASK = b'  <meta name="games" content="games">\n</head>'  # tells the page to send its games (page/share.js)
PUBLIC = {"/", "/index.html", "/sim_wasm.js", "/video.html", "/gameplay.mp4"}
PAGE_FILE = re.compile(r"/page/[a-z]+\.(js|css)")  # the only folder served


def tail(path, n):
    try:
        with open(path, errors="replace") as f:
            return f.read().splitlines()[-n:]
    except OSError:
        return []


def when(t):
    return time.strftime("%d %b %H:%M", time.localtime(t))


def run(*cmd):
    try:
        return subprocess.run(cmd, cwd=BASE_DIR, capture_output=True, text=True, timeout=5).stdout.strip()
    except Exception as e:
        return f"unavailable: {e}"


def progress_page():
    rendering = run("pgrep", "-f", r"^[^ ]*[Pp]ython[0-9.]* .*render_video\.py")
    renders = tail(os.path.join(BASE_DIR, "renders.log"), 15)
    files = []
    for name in ("index.html", *(f"page/{f}" for f in sorted(os.listdir(os.path.join(BASE_DIR, "page")))), "sim_wasm.js", "render_video.py", "video.html", "gameplay.mp4"):
        try:
            st = os.stat(os.path.join(BASE_DIR, name))
            files.append(f"{name:18} {when(st.st_mtime)}  {st.st_size / 1024:,.0f} KB")
        except OSError:
            files.append(f"{name:18} MISSING")
    sections = [
        ("Running now", "game server\n" + ("video render in progress" if rendering else "no render running")),
        ("Done (commits)", run("git", "log", "-12", "--format=%ad  %s", "--date=format:%d %b %H:%M")),
        ("Uncommitted changes", run("git", "status", "--short") or "none"),
        ("Next version (try it at /next/)", run("git", "-C", NEXT_DIR, "log", "-8", "--format=%ad  %s", "--date=format:%d %b %H:%M", "main..HEAD") or "none"),
        ("Games people played (scripts/replay.py)", "\n".join(tail(os.path.join(BASE_DIR, "local", "games", "report.txt"), 40)) or "none replayed yet"),
        ("Failed renders", "\n".join(l for l in renders if " FAILED " in l) or "none logged"),
        ("Renders", "\n".join(reversed(renders)) or "none logged yet"),
        ("Files", "\n".join(files)),
        ("Server log", "\n".join(tail(os.path.join(BASE_DIR, "server.log"), 20)) or "empty"),
    ]
    body = "".join(f"<h2>{t}</h2><pre>{html.escape(c)}</pre>" for t, c in sections)
    return (
        '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
        '<meta http-equiv="refresh" content="15"><title>Isoshards Mini — progress</title>'
        "<style>body{font:15px -apple-system,sans-serif;margin:16px;background:#0f172a;color:#e2e8f0}"
        "pre{white-space:pre-wrap;word-break:break-word;background:#1e293b;padding:10px;border-radius:8px;font-size:12px}"
        "h2{font-size:15px}a{color:#38bdf8}</style>"
        f'<h1>Isoshards Mini</h1><p><a href="../">Play</a> · <a href="../next/">Next version</a> · <a href="../video.html">Video</a> · updated {when(time.time())}</p>'
        + body
    )


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def do_POST(self):
        # A recorded game: scripts/replay.py plays it again
        size = int(self.headers.get("Content-Length") or 0)
        if not self.path.endswith("/games") or not 0 < size < 100_000:
            return self.send_error(404)
        try:
            game = json.loads(self.rfile.read(size))
            name = re.fullmatch(r"[0-9a-f]{32}", game["id"])[0]
            kept = {k: str(game[k]) for k in ("id", "rules", "tape")}
        except (ValueError, KeyError, TypeError):
            return self.send_error(400)
        os.makedirs(GAMES_DIR, exist_ok=True)
        path = os.path.join(GAMES_DIR, name + ".json")
        if not os.path.exists(path) or os.path.getsize(path) <= len(json.dumps(kept)):
            with open(path, "w") as f:
                json.dump(kept, f)
        self.send_response(204)
        self.end_headers()

    def send_bytes(self, data):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        return io.BytesIO(data)

    def send_head(self):
        path = self.path.split("?", 1)[0]
        if path == "/progress":
            self.send_response(301)
            self.send_header("Location", "progress/")
            self.end_headers()
            return None
        if path == "/progress/":
            return self.send_bytes(progress_page().encode())
        self.directory = BASE_DIR
        if path == "/next":
            self.send_response(301)
            self.send_header("Location", "next/")
            self.end_headers()
            return None
        if path.startswith("/next/") and os.path.isdir(NEXT_DIR):
            self.directory = NEXT_DIR
            path, self.path = path[5:], self.path[5:]
        if path not in PUBLIC and not PAGE_FILE.fullmatch(path):
            self.send_error(404)
            return None
        if path in ("/", "/index.html"):
            with open(os.path.join(self.directory, "index.html"), "rb") as f:
                return self.send_bytes(f.read().replace(b"</head>", ASK, 1))
        return super().send_head()


class Server(http.server.ThreadingHTTPServer):
    # The page asks for ten files at once. With the usual line of 5, some were turned away and the
    # game came up half loaded.
    request_queue_size = 128


def main():
    handler = functools.partial(Handler, directory=BASE_DIR)
    server = Server((BIND_HOST, PORT), handler)
    print(f"Serving {BASE_DIR} at http://{BIND_HOST}:{PORT}/", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
