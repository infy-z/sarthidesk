# SarthiDesk v0.1.0 — School & institute WhatsApp CRM in Rust

First public release. Free and open source (MIT).

SarthiDesk turns scattered WhatsApp chats into a school/institute office:
students, parents, attendance, fees and admissions in one desk — with opt-in
protection and the exact message cost shown before every send.

## Highlights
- Contacts/students/tags, opt-in ledger with STOP honoured instantly
- Shared inbox model: unread, assignment, 24-hour service window
- Fee reminders to opted-in parents only, skipped count shown
- Admission pipeline: enquiry → demo → admitted → fee due → paid
- Broadcast guardrails: opted-in only, daily quality limit enforced
- India cost-before-send: marketing ₹0.8631, utility ₹0.115 + GST
  (1,000 marketing = ₹1,018.46, shown before sending)
- **School workflows**: classes/sections circulars, attendance absence
  alerts with streak tracking, homework notices, exam & PTM reminders,
  transport delay by bus route, emergency closure (confirmation
  required), fee receipts — parent opt-in only, safeguarding first
- **Automation rules engine**: fee due / stage change / keyword / STOP /
  payment marked, absent marked, homework/exam/PTM/closure/transport →
  send template, move pipeline, assign, tag
- Zero-dependency Rust binary, builds offline, CLI + local web UI
- WhatsApp Cloud API adapter: env-only credentials, exact payload
  builder (live HTTPS transport next milestone; mock runs locally)

## Proof
- 19/19 tests pass (`cargo test --offline`)
- Demo: 2 fee reminders ₹0.27, automation fires, school absence/homework/PTM lines print

## Install
See INSTALL.md — Path A local demo in 2 minutes, Path B Meta setup.

Created by Md Zahid. Architecture inspired by wacrm (MIT), read as
reference; clean-room original code. WhatsApp is a trademark of Meta;
not affiliated with or endorsed by Meta.
