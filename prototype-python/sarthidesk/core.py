"""SarthiDesk core — institute-first WhatsApp CRM, clean-room original.
SQLite store, zero dependencies. Official WhatsApp Cloud API only."""
import json, re, sqlite3, time

# India per-message rates verified 2026-12-30 (Meta pricing, +GST).
RATES_INR = {"marketing": 0.8631, "utility": 0.115, "authentication": 0.115, "service": 0.115}
GST = 0.18
CATEGORIES = tuple(RATES_INR)
STAGES = ["enquiry", "demo", "admitted", "fee_due", "paid"]
STOP_WORDS = {"STOP", "UNSUBSCRIBE", "BAND KARO", "BAND"}

def cost_preview(count, category, free_service_remaining=0):
    if category not in RATES_INR: raise ValueError(f"category must be one of {CATEGORIES}")
    billable = count
    if category == "service":
        billable = max(0, count - free_service_remaining)
    subtotal = round(billable * RATES_INR[category], 2)
    return {"count": count, "category": category, "billable": billable,
            "rate_inr": RATES_INR[category], "subtotal_inr": subtotal,
            "gst_inr": round(subtotal * GST, 2), "total_inr": round(subtotal * (1 + GST), 2)}

SCHEMA = """
CREATE TABLE IF NOT EXISTS contacts(id INTEGER PRIMARY KEY, name TEXT, phone TEXT UNIQUE,
  tags TEXT DEFAULT '[]', student TEXT DEFAULT '', class_name TEXT DEFAULT '',
  opted_in INTEGER DEFAULT 0, created REAL);
CREATE TABLE IF NOT EXISTS opt_in_ledger(id INTEGER PRIMARY KEY, contact_id INTEGER,
  action TEXT, source TEXT, wording TEXT, at REAL);
CREATE TABLE IF NOT EXISTS conversations(id INTEGER PRIMARY KEY, contact_id INTEGER UNIQUE,
  assignee TEXT DEFAULT '', status TEXT DEFAULT 'open', last_inbound REAL DEFAULT 0);
CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY, conversation_id INTEGER,
  direction TEXT, body TEXT, at REAL, read INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS templates(id INTEGER PRIMARY KEY, name TEXT UNIQUE,
  category TEXT, body TEXT, status TEXT DEFAULT 'draft');
CREATE TABLE IF NOT EXISTS fees(id INTEGER PRIMARY KEY, contact_id INTEGER, month TEXT,
  amount_inr REAL, paid INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS deals(id INTEGER PRIMARY KEY, contact_id INTEGER, title TEXT, stage TEXT);
CREATE TABLE IF NOT EXISTS audit(id INTEGER PRIMARY KEY, event TEXT, detail TEXT, at REAL);
"""

class CRM:
    def __init__(self, db_path="sarthidesk.db", adapter=None):
        from .adapter import MockAdapter
        self.db = sqlite3.connect(db_path); self.db.row_factory = sqlite3.Row
        self.db.executescript(SCHEMA); self.db.commit()
        self.adapter = adapter or MockAdapter()

    def _audit(self, event, detail=""):
        self.db.execute("INSERT INTO audit(event,detail,at) VALUES(?,?,?)", (event, detail, time.time()))
    def _row(self, q, args=()):
        r = self.db.execute(q, args).fetchone(); return dict(r) if r else None
    def _rows(self, q, args=()):
        return [dict(r) for r in self.db.execute(q, args).fetchall()]

    # contacts + opt-in
    def add_contact(self, name, phone, tags=None, student="", class_name=""):
        cur = self.db.execute("INSERT INTO contacts(name,phone,tags,student,class_name,created) VALUES(?,?,?,?,?,?)",
            (name, phone, json.dumps(tags or []), student, class_name, time.time()))
        self.db.commit(); return self.get_contact(cur.lastrowid)
    def get_contact(self, cid):
        c = self._row("SELECT * FROM contacts WHERE id=?", (cid,))
        if c: c["opted_in"] = bool(c["opted_in"]); c["tags"] = json.loads(c["tags"])
        return c
    def contacts(self): return [self.get_contact(r["id"]) for r in self._rows("SELECT id FROM contacts ORDER BY id")]
    def record_opt_in(self, cid, source, wording):
        self.db.execute("UPDATE contacts SET opted_in=1 WHERE id=?", (cid,))
        self.db.execute("INSERT INTO opt_in_ledger(contact_id,action,source,wording,at) VALUES(?,?,?,?,?)",
                        (cid, "opt_in", source, wording, time.time())); self.db.commit()
    def record_opt_out(self, cid, source="STOP"):
        self.db.execute("UPDATE contacts SET opted_in=0 WHERE id=?", (cid,))
        self.db.execute("INSERT INTO opt_in_ledger(contact_id,action,source,wording,at) VALUES(?,?,?,?,?)",
                        (cid, "opt_out", source, "", time.time())); self.db.commit()
    def opt_in_ledger(self, cid):
        return self._rows("SELECT * FROM opt_in_ledger WHERE contact_id=? ORDER BY id", (cid,))

    # inbox
    def handle_inbound(self, phone, body):
        c = self._row("SELECT * FROM contacts WHERE phone=?", (phone,))
        if not c: c = self.add_contact(phone, phone)
        conv = self._row("SELECT * FROM conversations WHERE contact_id=?", (c["id"],))
        if not conv:
            cur = self.db.execute("INSERT INTO conversations(contact_id) VALUES(?)", (c["id"],))
            conv = {"id": cur.lastrowid}
        self.db.execute("UPDATE conversations SET last_inbound=? WHERE id=?", (time.time(), conv["id"]))
        self.db.execute("INSERT INTO messages(conversation_id,direction,body,at) VALUES(?,?,?,?)",
                        (conv["id"], "in", body, time.time())); self.db.commit()
        if body.strip().upper() in STOP_WORDS:
            self.record_opt_out(c["id"]); self._audit("stop", phone); self.db.commit()
        return conv["id"]
    def inbox(self):
        rows = self._rows("""SELECT cv.*, ct.name, ct.phone,
          (SELECT COUNT(*) FROM messages m WHERE m.conversation_id=cv.id AND m.direction='in' AND m.read=0) unread
          FROM conversations cv JOIN contacts ct ON ct.id=cv.contact_id ORDER BY cv.last_inbound DESC""")
        return rows
    def assign_conversation(self, conv_id, assignee):
        self.db.execute("UPDATE conversations SET assignee=? WHERE id=?", (assignee, conv_id)); self.db.commit()
    def mark_read(self, conv_id):
        self.db.execute("UPDATE messages SET read=1 WHERE conversation_id=?", (conv_id,)); self.db.commit()
    def in_service_window(self, contact_id, now=None):
        conv = self._row("SELECT * FROM conversations WHERE contact_id=?", (contact_id,))
        if not conv or not conv["last_inbound"]: return False
        return ((now or time.time()) - conv["last_inbound"]) < 24 * 3600

    # templates
    def create_template(self, name, category, body):
        if category not in CATEGORIES: raise ValueError(f"category must be one of {CATEGORIES}")
        cur = self.db.execute("INSERT INTO templates(name,category,body) VALUES(?,?,?)", (name, category, body))
        self.db.commit(); return self._row("SELECT * FROM templates WHERE id=?", (cur.lastrowid,))
    def render_template(self, template_id, params):
        t = self._row("SELECT * FROM templates WHERE id=?", (template_id,))
        out = t["body"]
        for i, p in enumerate(params, 1): out = out.replace("{{%d}}" % i, str(p))
        if re.search(r"\{\{\d+\}\}", out): raise ValueError("missing template params")
        return out

    # fees
    def add_fee(self, contact_id, month, amount_inr):
        cur = self.db.execute("INSERT INTO fees(contact_id,month,amount_inr) VALUES(?,?,?)",
                              (contact_id, month, amount_inr)); self.db.commit(); return cur.lastrowid
    def fees_due(self):
        return self._rows("""SELECT f.*, ct.name, ct.phone, ct.student, ct.opted_in FROM fees f
                             JOIN contacts ct ON ct.id=f.contact_id WHERE f.paid=0 ORDER BY f.id""")
    def fee_reminder_preview(self, template_id):
        t = self._row("SELECT * FROM templates WHERE id=?", (template_id,))
        due = self.fees_due()
        ok = [f for f in due if f["opted_in"]]
        return {"recipients": len(ok), "skipped_no_optin": len(due) - len(ok),
                "cost": cost_preview(len(ok), t["category"]), "fees": ok}
    def send_fee_reminders(self, template_id):
        t = self._row("SELECT * FROM templates WHERE id=?", (template_id,))
        preview = self.fee_reminder_preview(template_id); sent = 0
        for f in preview["fees"]:
            self.adapter.send_template(f["phone"], t["name"], [f["name"], f["amount_inr"]])
            sent += 1
        self._audit("fee_reminders_sent", str(sent)); self.db.commit()
        return {"sent": sent, "cost": preview["cost"]}

    # pipeline
    def create_deal(self, contact_id, title):
        cur = self.db.execute("INSERT INTO deals(contact_id,title,stage) VALUES(?,?,?)",
                              (contact_id, title, STAGES[0])); self.db.commit()
        return self._row("SELECT * FROM deals WHERE id=?", (cur.lastrowid,))
    def move_deal(self, deal_id, stage):
        if stage not in STAGES: raise ValueError(f"stage must be one of {STAGES}")
        d = self._row("SELECT * FROM deals WHERE id=?", (deal_id,))
        if STAGES.index(stage) != STAGES.index(d["stage"]) + 1:
            raise ValueError(f"move one stage at a time: {d['stage']} -> {STAGES[STAGES.index(d['stage'])+1]}")
        self.db.execute("UPDATE deals SET stage=? WHERE id=?", (stage, deal_id)); self.db.commit()
    def pipeline_counts(self):
        counts = {s: 0 for s in STAGES}
        for r in self._rows("SELECT stage, COUNT(*) n FROM deals GROUP BY stage"): counts[r["stage"]] = r["n"]
        return counts

    # broadcast guardrails
    def broadcast_preview(self, template_id, daily_limit=250, sent_today=0):
        t = self._row("SELECT * FROM templates WHERE id=?", (template_id,))
        recipients = self.db.execute("SELECT COUNT(*) FROM contacts WHERE opted_in=1").fetchone()[0]
        allowed, reason = True, ""
        if recipients + sent_today > daily_limit:
            allowed, reason = False, f"exceeds daily limit {daily_limit} (quality/messaging tier)"
        return {"recipients": recipients, "allowed": allowed, "reason": reason,
                "cost": cost_preview(recipients, t["category"])}
    def send_broadcast(self, template_id, daily_limit=250, sent_today=0, params=None):
        p = self.broadcast_preview(template_id, daily_limit, sent_today)
        if not p["allowed"]: raise ValueError(p["reason"])
        t = self._row("SELECT * FROM templates WHERE id=?", (template_id,))
        sent = 0
        for c in self.contacts():
            if c["opted_in"]:
                self.adapter.send_template(c["phone"], t["name"], params or []); sent += 1
        self._audit("broadcast_sent", str(sent)); self.db.commit()
        return {"sent": sent, "cost": p["cost"]}

    def dashboard(self):
        return {"contacts": self.db.execute("SELECT COUNT(*) FROM contacts").fetchone()[0],
                "opted_in": self.db.execute("SELECT COUNT(*) FROM contacts WHERE opted_in=1").fetchone()[0],
                "unread": sum(r["unread"] for r in self.inbox()),
                "fees_due_inr": self.db.execute("SELECT COALESCE(SUM(amount_inr),0) FROM fees WHERE paid=0").fetchone()[0],
                "pipeline": self.pipeline_counts()}
