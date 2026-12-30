"""WhatsApp sending adapters. Mock for local demo; Cloud API via env only."""
import json, os, urllib.request

class MockAdapter:
    """Records sends locally. No network, no credentials."""
    def __init__(self): self.sent = []
    def send_template(self, phone, template_name, params):
        msg = {"kind": "template", "phone": phone, "template": template_name, "params": list(params)}
        self.sent.append(msg); return {"ok": True, "mock": True, "id": f"mock-{len(self.sent)}"}
    def send_text(self, phone, text):
        msg = {"kind": "text", "phone": phone, "text": text}
        self.sent.append(msg); return {"ok": True, "mock": True, "id": f"mock-{len(self.sent)}"}

class CloudAPIAdapter:
    """Official WhatsApp Cloud API. Credentials from environment ONLY:
    WHATSAPP_TOKEN, WHATSAPP_PHONE_NUMBER_ID. Never hardcode, never log."""
    def __init__(self, version="v21.0"):
        self.version = version
    def _creds(self):
        token = os.environ.get("WHATSAPP_TOKEN")
        phone_id = os.environ.get("WHATSAPP_PHONE_NUMBER_ID")
        if not token or not phone_id:
            raise RuntimeError("Set WHATSAPP_TOKEN and WHATSAPP_PHONE_NUMBER_ID env vars (Meta app dashboard).")
        return token, phone_id
    def _post(self, payload):
        token, phone_id = self._creds()
        req = urllib.request.Request(
            f"https://graph.facebook.com/{self.version}/{phone_id}/messages",
            data=json.dumps(payload).encode(),
            headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=30) as r:
            return json.loads(r.read().decode())
    def send_template(self, phone, template_name, params, language="en"):
        return self._post({"messaging_product": "whatsapp", "to": phone.lstrip("+"),
            "type": "template", "template": {"name": template_name, "language": {"code": language},
            "components": [{"type": "body", "parameters": [{"type": "text", "text": str(p)} for p in params]}]}})
    def send_text(self, phone, text):
        return self._post({"messaging_product": "whatsapp", "to": phone.lstrip("+"),
            "type": "text", "text": {"body": text}})
