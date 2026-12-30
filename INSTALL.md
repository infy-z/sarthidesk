# Installing SarthiDesk — step by step

Two paths: **Path A** runs the demo locally in 2 minutes (no Meta account).
**Path B** connects your real WhatsApp number through Meta's official
WhatsApp Cloud API. Do Path A first; it proves everything works.

---

## Path A — Local demo (no credentials, works offline)

### Step 1: Install Rust
- Windows/macOS/Linux: install from https://rustup.rs (one command / installer)
- Verify: `cargo --version` prints a version

### Step 2: Get the code
```bash
git clone https://github.com/infy-z/sarthidesk.git
cd sarthidesk
```

### Step 3: Run the tests (optional, proves the build)
```bash
cargo test --offline
```
Expected: `13 passed; 0 failed`

### Step 4: Run the demo
```bash
cargo run -- demo
```
You should see fee-reminder preview with cost, mock sends, dashboard,
pipeline, and two automation lines (keyword rule + payment tag).

### Step 5: Check message costs before you ever send
```bash
cargo run -- cost 1000 marketing   # ₹1018.46 incl GST
cargo run -- cost 100 utility
```

### Step 6: Open the local web UI
```bash
cargo run -- serve 8765
```
Open http://127.0.0.1:8765 in your browser. Stop with Ctrl+C.

### Step 7 (optional): Build the release binary
```bash
cargo build --release --offline
./target/release/sarthidesk demo
```
One self-contained binary; copy it anywhere.

---

## School setup notes

Schools and coaching institutes use the same install. For a school:
add parents as contacts with class + section (e.g. 9-B), record opt-in
at admission, seed the school templates (`absence_alert`,
`homework_notice`, `exam_reminder`, `ptm_reminder`, `transport_delay`,
`emergency_closure`, `fee_receipt`) and get each approved in Meta
template manager before live sending. Tag bus parents `route:R2` etc.
Emergency closure always asks for explicit confirmation before sending.

## Path B — Connect real WhatsApp (Meta Cloud API)

> v0.1.0 builds the exact Cloud API payload and verifies credentials;
> live HTTPS sending arrives in the next milestone. Complete these steps
> now so your number, templates and limits are ready. Never share your
> token with anyone, and never commit it to git.

### Step 1: Meta Business account
1. Go to https://business.facebook.com and create/verify your business
2. Keep business name, address and documents consistent — verification checks them

### Step 2: Create a Meta app with WhatsApp
1. https://developers.facebook.com → My Apps → Create App → Business type
2. Add the **WhatsApp** product to the app

### Step 3: WhatsApp Business Account (WABA) + number
1. In the app's WhatsApp section, create/select a WABA
2. Add a dedicated phone number (not your personal WhatsApp number;
   a number already on WhatsApp must be migrated or use a fresh SIM)
3. Verify the number with the OTP Meta sends

### Step 4: Get your credentials
From WhatsApp → API Setup in the app dashboard:
- **Phone number ID** → environment variable `WHATSAPP_PHONE_NUMBER_ID`
- **Access token** → environment variable `WHATSAPP_TOKEN`
  (use a permanent System User token for production, not the 24-hour test token)

Set them in your shell — never in code, never in git:
```bash
export WHATSAPP_TOKEN="your-token-here"
export WHATSAPP_PHONE_NUMBER_ID="your-phone-number-id"
```
Windows PowerShell:
```powershell
$env:WHATSAPP_TOKEN="your-token-here"
$env:WHATSAPP_PHONE_NUMBER_ID="your-phone-number-id"
```

### Step 5: Create message templates
1. WhatsApp Manager → Message Templates → Create
2. Fee reminder example (category **Utility**):
   `Namaste {{1}}, fees ₹{{2}} due hai. Dhanyavaad.`
3. Submit and wait for approval (usually minutes to a day)
4. Marketing templates (offers, admissions open) need category **Marketing**

### Step 6: Webhook (for replies, STOP, delivery status)
1. Your server must expose an HTTPS endpoint (next milestone ships this)
2. In the app dashboard: WhatsApp → Configuration → Webhook
3. Subscribe to `messages`; verify with your chosen verify token
4. SarthiDesk verifies Meta's HMAC signature before trusting any event

### Step 7: Opt-in before you message
- Collect explicit opt-in (admission form / first message) and record it
- Honour STOP instantly — SarthiDesk does this in the ledger
- Start within your messaging tier limit; quality rating grows with good behaviour

## Costs in India (verified 2026-12-30, +18% GST)

| Category | Per message | Example |
|---|---|---|
| Marketing | ₹0.8631 | 1,000 = ₹1,018.46 incl GST |
| Utility | ₹0.115 | 100 fee reminders ≈ ₹13.57 incl GST |
| Authentication | ₹0.115 | OTP messages |
| Service | ₹0.115 | First 1,000 service conversations/month free |

Meta revises prices periodically — always check `sarthidesk cost` output
and Meta's pricing page before a large broadcast. Plus your hosting
(a small VPS is enough) and domain if you host the UI publicly.

## Troubleshooting

- **`cargo: command not found`** — Rust not installed or PATH missing;
  reinstall from https://rustup.rs and reopen the terminal.
- **Port already in use** — choose another: `cargo run -- serve 9000`
- **`Set WHATSAPP_TOKEN and WHATSAPP_PHONE_NUMBER_ID`** — env vars missing
  in this shell; set them (Step 4) in the same terminal you run from.
- **Template rejected** — usually category mismatch or promotional wording
  in a Utility template; edit wording and resubmit.
- **Number flagged / quality drop** — too many blocks/reports; stop
  broadcasts, message only opted-in contacts, let quality recover.
- **Demo data file** — `sarthidesk.tsv` is created by the demo; delete it
  anytime to reset. It is git-ignored.

## Upgrade
```bash
git pull
cargo test --offline
cargo build --release --offline
```

## Uninstall
Delete the project folder and the binary. If you connected Meta, remove
the app/WABA number in Meta Business settings. No data leaves your machine
in Path A; in Path B your data lives where you host it.
