"""CLI: python3 -m sarthidesk.cli demo|dashboard|contacts|cost|serve"""
import argparse, json, os
from .core import CRM, cost_preview

def demo(crm):
    asha = crm.add_contact("Asha (Adil's parent)", "+919999900001", tags=["class-9"], student="Adil", class_name="9")
    ravi = crm.add_contact("Ravi (Samar's parent)", "+919999900002", tags=["class-9"], student="Samar", class_name="9")
    lead = crm.add_contact("New enquiry — Class 10", "+919999900004")
    for c in (asha, ravi): crm.record_opt_in(c["id"], source="admission-form", wording="fee reminders on WhatsApp")
    crm.add_fee(asha["id"], "2026-11", 1500); crm.add_fee(ravi["id"], "2026-11", 1500)
    t = crm.create_template("fee_reminder", "utility", "Namaste {{1}}, fees ₹{{2}} due hai. Dhanyavaad.")
    crm.handle_inbound(ravi["phone"], "Fees kab deni hai?")
    d = crm.create_deal(lead["id"], "Class 10 admission"); crm.move_deal(d["id"], "demo")
    preview = crm.fee_reminder_preview(t["id"])
    print("Fee reminder preview:", json.dumps({k: preview[k] for k in ("recipients", "skipped_no_optin", "cost")}, indent=2))
    print("Sent (mock):", crm.send_fee_reminders(t["id"]))
    print("Dashboard:", json.dumps(crm.dashboard(), indent=2))

def main():
    p = argparse.ArgumentParser(prog="sarthidesk"); p.add_argument("--db", default="sarthidesk.db")
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("demo"); sub.add_parser("dashboard"); sub.add_parser("contacts")
    c = sub.add_parser("cost"); c.add_argument("count", type=int); c.add_argument("category")
    s = sub.add_parser("serve"); s.add_argument("--port", type=int, default=8765)
    a = p.parse_args(); crm = CRM(a.db)
    if a.cmd == "demo": demo(crm)
    elif a.cmd == "dashboard": print(json.dumps(crm.dashboard(), indent=2))
    elif a.cmd == "contacts": print(json.dumps(crm.contacts(), indent=2))
    elif a.cmd == "cost": print(json.dumps(cost_preview(a.count, a.category), indent=2))
    elif a.cmd == "serve":
        from .web import serve; serve(crm, a.port)
if __name__ == "__main__": main()
