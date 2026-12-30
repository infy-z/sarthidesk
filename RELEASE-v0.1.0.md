# SarthiDesk v0.1.0 — Institute-first WhatsApp CRM in Rust

First public release. Free and open source (MIT).

SarthiDesk turns scattered WhatsApp chats into an institute office:
students, parents, fees and admissions in one desk — with opt-in
protection and the exact message cost shown before every send.

## Highlights
- Contacts/students/tags, opt-in ledger with STOP honoured instantly
- Shared inbox model: unread, assignment, 24-hour service window
- Fee reminders to opted-in parents only, skipped count shown
- Admission pipeline: enquiry → demo → admitted → fee due → paid
- Broadcast guardrails: opted-in only, daily quality limit enforced
- India cost-before-send: marketing ₹0.8631, utility ₹0.115 + GST
  (1,000 marketing = ₹1,018.46, shown before sending)
- **Automation rules engine**: fee due / stage change / keyword / STOP /
  payment marked → send template, move pipeline, assign, tag
- Zero-dependency Rust binary, builds offline, CLI + local web UI
- WhatsApp Cloud API adapter: env-only credentials, exact payload
  builder (live HTTPS transport next milestone; mock runs locally)

## Proof
- 13/13 tests pass (`cargo test --offline`)
- Demo: 2 fee reminders, cost ₹0.27, automation keyword + payment rules fire

## Install
See INSTALL.md — Path A local demo in 2 minutes, Path B Meta setup.

Created by Md Zahid. Architecture inspired by wacrm (MIT), read as
reference; clean-room original code. WhatsApp is a trademark of Meta;
not affiliated with or endorsed by Meta.
