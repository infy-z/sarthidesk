# SarthiDesk — the school & institute WhatsApp CRM in Rust

**Sarthi** (सारथी) is the guide who drives the chariot so the warrior can
focus on the battle. SarthiDesk drives your school or institute's WhatsApp office —
attendance alerts, fees, admissions, parents — so you can focus on teaching.

Free and open source (MIT). One small Rust binary. No subscription to use
the software; you only pay Meta's per-message charges, shown to you
**before** every send.

## Why this exists

Indian schools, coaching institutes and tutors run on WhatsApp — and
lose money inside it:

- Fee reminders are typed one parent at a time, or forgotten.
- Admission enquiries reply late and join the institute that answered first.
- Nobody knows who opted in, who said STOP, who paid, who promised.
- Bulk messages sent carelessly get the number flagged or banned.

Generic CRMs are built for sales teams. School ERPs are heavy and costly.
SarthiDesk is built for exactly one workflow, by someone who runs it:
**students, parents, attendance, fees, admissions — on WhatsApp, safely.**

## Why it matters

| Problem | SarthiDesk answer |
|---|---|
| Fee reminders eat hours | One click, opt-in parents only, exact cost shown first |
| Enquiries go cold | Admission pipeline: enquiry → demo → admitted → fee due → paid |
| Number gets banned for spam | Opt-in ledger + STOP handling + daily broadcast guardrails |
| Surprise Meta bills | India cost-before-send, GST included, per category |
| Staff reply from personal phones | Shared inbox model with assignment and 24-hour window |
| Software rent every month | MIT open source, self-host, single binary, works offline for demo |

## Features (v0.1.0)

- **Contacts** — students, parents, class, tags
- **Opt-in ledger** — when, where, what wording; STOP / BAND KARO honoured instantly
- **Shared inbox** — unread counts, assignment, 24-hour service window
- **Templates** — utility / marketing / authentication / service categories
- **Cost-before-send (India)** — marketing ₹0.8631, utility ₹0.115 per message + GST; 1,000 marketing = ₹1,018.46 shown before you send
- **Fee reminders** — due list, opt-in filter, skipped count, mock or Cloud API adapter
- **Admission pipeline** — one stage at a time, no skipping, stage counts
- **Broadcast guardrails** — opted-in only, daily quality limit enforced
- **School workflows** — built for schools, not only coaching:
  - Classes & sections: circulars to one class, or one section (9-B)
  - Attendance: absent marked → absence alert to opted-in parent same morning; consecutive-absence streak tracked
  - Homework notices, exam reminders, PTM reminders (utility templates, Hindi/English)
  - Transport delay notice to parents on that bus route only
  - Emergency closure broadcast — explicit confirmation required, opt-in only, daily limit enforced
  - Fee receipt on payment; safeguarding: parent opt-in only, STOP honoured, students not messaged directly by default
- **Automation rules engine** — triggers → actions, integrated:
  - Triggers: fee due, admission stage change, keyword reply, STOP, payment marked, absent marked, homework assigned, exam scheduled, PTM scheduled, emergency closure, transport delay
  - Actions: send template (opt-in only), move pipeline, assign staff, tag contact
  - Disabled rules never run; every run written to the audit log
- **Audit log + TSV persistence** — zero dependencies, builds offline
- **Local web UI + CLI** — `demo`, `cost`, `serve`
- **WhatsApp Cloud API adapter** — credentials from environment variables only, exact payload builder (HTTPS transport is the next milestone; mock adapter runs everything locally today)

## Quickstart (2 minutes)

```bash
git clone https://github.com/infy-z/sarthidesk.git
cd sarthidesk
cargo run -- demo
cargo run -- cost 1000 marketing
cargo run -- serve 8765   # http://127.0.0.1:8765
```

Demo output:

```text
Fee reminder preview: recipients=2 skipped_no_optin=0 cost=₹0.27 incl GST
Sent (mock): 2
Dashboard: contacts=3 opted_in=2 unread=1 fees_due=₹3000
Pipeline: {"demo": 1, "paid": 0, "enquiry": 0, "fee_due": 0, "admitted": 0}
Automation: rule 'fees keyword' sent template fee_reminder to +919999900001
Automation: rule 'paid tag' tagged paid
School absence alert sent: true
School homework circular (9-B): 2
School PTM reminder (9-B): 2
School emergency closure unconfirmed blocked: true
```

Full step-by-step installation, Meta WhatsApp setup, costs and
troubleshooting: **[INSTALL.md](INSTALL.md)**

## How it was created

SarthiDesk is a clean-room original written in Rust by **Md Zahid**,
a Senior AI Engineer from Delhi who also runs a coaching institute —
the fee and admission workflow in this tool is his lived daily work.
Architecture patterns (contacts/tags, conversations, templates,
pipelines, broadcasts, automations) were learned by reading the
open-source [wacrm](https://github.com/ArnasDon/wacrm) project (MIT)
as reference; no wacrm code, assets or branding were copied.
Zero external crates: the whole core builds offline into one binary,
with 19 tests covering opt-in, cost, pipeline, broadcast guardrails,
automation and school workflows.

## Architecture

```text
src/lib.rs    Core: contacts, ledger, inbox, templates, fees, pipeline,
              broadcasts, automation, school workflows, adapters, persistence
src/main.rs   CLI (demo / cost / serve) + local web UI
prototype-python/  Earlier Python prototype, kept for reference
```

Roadmap: HTTPS Cloud API transport + webhook (HMAC) → SQLite/Postgres →
multi-institute tenancy → template submission/status → AI reply drafts
with human handoff and evaluation guardrails.

## Open source, with paid help if you want it

The software is MIT — free forever, fork it, sell services around it.
If you run a school or institute and want it done for you, Md offers:

- **Setup ₹9,999–14,999** — Meta business/WABA, number, templates, training (Hindi/English)
- **Care ₹1,999–2,999/month** — hosting, support, updates
- Meta message charges pass through at cost, shown upfront

## Contributing

Issues and pull requests welcome. Keep the core zero-dependency if you
can, add a test for every behaviour, and never commit tokens or real
parent/student data. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

- Created and maintained by **Md Zahid** — https://github.com/infy-z
- Inspired by the architecture of [wacrm](https://github.com/ArnasDon/wacrm) (MIT), read as reference; clean-room original code
- Built with Rust; message delivery via Meta's official WhatsApp Cloud API
- WhatsApp is a trademark of Meta Platforms, Inc. SarthiDesk is not affiliated with or endorsed by Meta.

## Licence

MIT — see [LICENSE](LICENSE). Copyright (c) 2026 Md Zahid.
