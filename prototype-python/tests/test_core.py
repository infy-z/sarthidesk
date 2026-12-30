import os, sys, tempfile, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
from sarthidesk.core import CRM, cost_preview, RATES_INR
from sarthidesk.adapter import MockAdapter, CloudAPIAdapter

class TestCRM(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.NamedTemporaryFile(suffix=".db", delete=False); self.tmp.close()
        self.mock = MockAdapter()
        self.crm = CRM(self.tmp.name, adapter=self.mock)
    def tearDown(self): os.unlink(self.tmp.name)

    def test_contact_optin_ledger_and_stop(self):
        c = self.crm.add_contact("Asha Parent", "+919999900001", tags=["class-9"], student="Adil", class_name="9")
        self.assertFalse(c["opted_in"])
        self.crm.record_opt_in(c["id"], source="admission-form", wording="fee reminders")
        self.assertTrue(self.crm.get_contact(c["id"])["opted_in"])
        self.crm.handle_inbound(c["phone"], "STOP")
        self.assertFalse(self.crm.get_contact(c["id"])["opted_in"])
        ledger = self.crm.opt_in_ledger(c["id"])
        self.assertEqual([e["action"] for e in ledger], ["opt_in", "opt_out"])

    def test_inbox_window_and_unread(self):
        c = self.crm.add_contact("Ravi", "+919999900002")
        self.crm.handle_inbound(c["phone"], "Fees kab deni hai?")
        inbox = self.crm.inbox()
        self.assertEqual(inbox[0]["unread"], 1)
        self.assertTrue(self.crm.in_service_window(c["id"]))
        self.crm.assign_conversation(inbox[0]["id"], "Md")
        self.crm.mark_read(inbox[0]["id"])
        self.assertEqual(self.crm.inbox()[0]["unread"], 0)

    def test_cost_preview_india(self):
        p = cost_preview(1000, "marketing")
        self.assertAlmostEqual(p["subtotal_inr"], 863.10, places=2)
        self.assertAlmostEqual(p["total_inr"], 863.10 * 1.18, places=2)
        s = cost_preview(1500, "service", free_service_remaining=1000)
        self.assertEqual(s["billable"], 500)
        self.assertAlmostEqual(s["subtotal_inr"], 57.50, places=2)

    def test_template_render_and_category(self):
        t = self.crm.create_template("fee_reminder", "utility", "Namaste {{1}}, {{2}} ki fees ₹{{3}} due hai.")
        self.assertEqual(self.crm.render_template(t["id"], ["Asha", "Adil", "1500"]),
                         "Namaste Asha, Adil ki fees ₹1500 due hai.")
        with self.assertRaises(ValueError):
            self.crm.create_template("bad", "spam", "x")

    def test_fee_reminders_optin_only(self):
        a = self.crm.add_contact("Asha", "+919999900001", student="Adil", class_name="9")
        b = self.crm.add_contact("NoConsent", "+919999900003", student="X", class_name="9")
        self.crm.record_opt_in(a["id"], source="form", wording="fee reminders")
        self.crm.add_fee(a["id"], "2026-11", 1500)
        self.crm.add_fee(b["id"], "2026-11", 1500)
        t = self.crm.create_template("fee_reminder", "utility", "Namaste {{1}}, fees ₹{{2}} due hai.")
        preview = self.crm.fee_reminder_preview(t["id"])
        self.assertEqual(preview["recipients"], 1)
        self.assertEqual(preview["skipped_no_optin"], 1)
        result = self.crm.send_fee_reminders(t["id"])
        self.assertEqual(result["sent"], 1)
        self.assertEqual(len(self.mock.sent), 1)

    def test_pipeline_stages(self):
        c = self.crm.add_contact("Lead", "+919999900004")
        d = self.crm.create_deal(c["id"], "Class 10 admission")
        self.assertEqual(d["stage"], "enquiry")
        self.crm.move_deal(d["id"], "demo"); self.crm.move_deal(d["id"], "admitted")
        self.assertEqual(self.crm.pipeline_counts()["admitted"], 1)
        with self.assertRaises(ValueError):
            self.crm.move_deal(d["id"], "paid")  # must pass fee_due first? no: invalid jump
    def test_broadcast_guardrails(self):
        for i in range(3):
            c = self.crm.add_contact(f"P{i}", f"+91999990001{i}")
            if i < 2: self.crm.record_opt_in(c["id"], source="form", wording="updates")
        t = self.crm.create_template("holiday", "marketing", "Holiday tomorrow")
        p = self.crm.broadcast_preview(t["id"], daily_limit=250)
        self.assertEqual(p["recipients"], 2); self.assertTrue(p["allowed"])
        p2 = self.crm.broadcast_preview(t["id"], daily_limit=1)
        self.assertFalse(p2["allowed"]); self.assertIn("daily limit", p2["reason"])
        with self.assertRaises(ValueError):
            self.crm.send_broadcast(t["id"], daily_limit=1)

    def test_cloud_adapter_env_only(self):
        old = {k: os.environ.pop(k, None) for k in ("WHATSAPP_TOKEN", "WHATSAPP_PHONE_NUMBER_ID")}
        try:
            with self.assertRaises(RuntimeError):
                CloudAPIAdapter().send_template("+919999900001", "fee_reminder", [])
        finally:
            for k, v in old.items():
                if v: os.environ[k] = v

    def test_dashboard_counts(self):
        c = self.crm.add_contact("Asha", "+919999900001")
        self.crm.record_opt_in(c["id"], source="form", wording="x")
        self.crm.add_fee(c["id"], "2026-11", 1500)
        d = self.crm.dashboard()
        self.assertEqual(d["contacts"], 1); self.assertEqual(d["opted_in"], 1)
        self.assertEqual(d["fees_due_inr"], 1500)

if __name__ == "__main__":
    unittest.main()
