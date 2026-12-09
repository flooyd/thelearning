# One-shot receiver for scripts/webshot/shot.sh: accepts a single POSTed
# canvas capture (PNG data URL from web/index.html ?capture= mode),
# writes it to argv[2], and exits.
import sys, base64, http.server
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        data = self.rfile.read(int(self.headers["Content-Length"])).decode()
        open(sys.argv[2], "wb").write(base64.b64decode(data.split(",", 1)[1]))
        self.send_response(204); self.end_headers()
        raise SystemExit
http.server.HTTPServer(("127.0.0.1", int(sys.argv[1])), H).handle_request()
