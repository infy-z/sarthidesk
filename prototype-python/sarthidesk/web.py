"""Simple local web UI (stdlib http.server). Local demo only — add auth before hosting."""
import html
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import urlparse, parse_qs
from .core import cost_preview, STAGES

def render(crm, query):
    d = crm.dashboard()
    cost_html = ""
    if "count" in query:
        p = cost_preview(int(query["count"][0]), query.get("category", ["utility"])[0])
        cost_html = f"<p>Cost: {p['count']} {p['category']} = ₹{p['total_inr']} incl. GST</p>"
    contacts = "".join(f"<tr><td>{html.escape(c['name'])}</td><td>{html.escape(c['phone'])}</td>"
                       f"<td>{html.escape(c['student'])}</td><td>{'yes' if c['opted_in'] else 'no'}</td></tr>"
                       for c in crm.contacts())
    pipeline = " · ".join(f"{s}: {d['pipeline'][s]}" for s in STAGES)
    return f"""<!doctype html><html><head><meta charset=utf-8><title>SarthiDesk</title>
<style>body{{font-family:system-ui;margin:2rem;background:#fff8ec;color:#222}}table{{border-collapse:collapse}}
td,th{{border:1px solid #ccc;padding:.4rem .8rem}}.card{{background:#fff;padding:1rem;border-radius:12px;margin:1rem 0}}</style></head>
<body><h1>SarthiDesk — institute WhatsApp CRM</h1>
<div class=card><b>Contacts</b> {d['contacts']} · <b>Opted in</b> {d['opted_in']} ·
<b>Unread</b> {d['unread']} · <b>Fees due</b> ₹{d['fees_due_inr']}<br><b>Pipeline</b> {pipeline}</div>
<div class=card><h2>Cost before send</h2><form><input name=count type=number value=100>
<select name=category><option>utility</option><option>marketing</option><option>service</option></select>
<button>Calculate</button></form>{cost_html}</div>
<div class=card><h2>Contacts</h2><table><tr><th>Name</th><th>Phone</th><th>Student</th><th>Opt-in</th></tr>{contacts}</table></div>
</body></html>"""

def serve(crm, port=8765):
    class H(BaseHTTPRequestHandler):
        def do_GET(self):
            q = parse_qs(urlparse(self.path).query)
            body = render(crm, q).encode()
            self.send_response(200); self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
        def log_message(self, *a): pass
    print(f"SarthiDesk UI http://127.0.0.1:{port}")
    HTTPServer(("127.0.0.1", port), H).serve_forever()
