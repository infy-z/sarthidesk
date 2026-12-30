use sarthidesk::*;
use std::io::{Read, Write};
use std::net::TcpListener;

fn demo() {
    let mut crm = Crm::new();
    let asha = crm.add_contact("Asha (Adil's parent)", "+919999900001", vec!["class-9".into()], "Adil", "9");
    let ravi = crm.add_contact("Ravi (Samar's parent)", "+919999900002", vec!["class-9".into()], "Samar", "9");
    let lead = crm.add_contact("New enquiry — Class 10", "+919999900004", vec![], "", "");
    for c in [asha, ravi] { crm.record_opt_in(c, "admission-form", "fee reminders on WhatsApp"); }
    crm.add_fee(asha, "2026-11", 1500.0); crm.add_fee(ravi, "2026-11", 1500.0);
    let t = crm.create_template("fee_reminder", Category::Utility, "Namaste {{1}}, fees ₹{{2}} due hai. Dhanyavaad.");
    crm.handle_inbound("+919999900002", "Fees kab deni hai?");
    let d = crm.create_deal(lead, "Class 10 admission"); crm.move_deal(d, "demo").unwrap();
    let (recipients, skipped, cost) = crm.fee_reminder_preview(t);
    println!("Fee reminder preview: recipients={recipients} skipped_no_optin={skipped} cost=₹{} incl GST", cost.total_inr);
    let mut mock = MockAdapter::default();
    println!("Sent (mock): {}", crm.send_fee_reminders(t, &mut mock).unwrap());
    let (contacts, opted, unread, fees) = crm.dashboard();
    println!("Dashboard: contacts={contacts} opted_in={opted} unread={unread} fees_due=₹{fees}");
    println!("Pipeline: {:?}", crm.pipeline_counts());
    // Automation demo: keyword reply + payment tag
    crm.add_rule("fees keyword", Trigger::Keyword("fees".into()), Action::SendTemplate("fee_reminder".into()));
    crm.add_rule("paid tag", Trigger::PaymentMarked, Action::Tag("paid".into()));
    for line in crm.run_automations(&Event::Keyword(asha, "fees".into()), &mut mock) { println!("Automation: {line}"); }
    let fee_id = crm.fees[0].id;
    for line in crm.mark_fee_paid(fee_id, &mut mock) { println!("Automation: {line}"); }
    // School demo: absence alert, homework circular, PTM, transport, closure guardrail
    crm.seed_school_templates(); crm.set_section(asha, "B"); crm.set_section(ravi, "B");
    println!("School absence alert sent: {}", crm.mark_attendance(ravi, "2026-12-30", false, &mut mock).unwrap());
    println!("School homework circular (9-B): {}", crm.homework_notice("9", Some("B"), "Maths Ch 5 Q1-10", 250, &mut mock).unwrap());
    println!("School PTM reminder (9-B): {}", crm.ptm_reminder("9", Some("B"), "10 Jan", "10:00", 250, &mut mock).unwrap());
    println!("School emergency closure unconfirmed blocked: {}", crm.emergency_closure("heavy rain", false, 250, &mut mock).is_err());
    crm.save("sarthidesk.tsv").ok();
}

fn serve(port: u16) {
    let mut crm = Crm::new();
    let a = crm.add_contact("Asha (Adil's parent)", "+919999900001", vec![], "Adil", "9");
    crm.record_opt_in(a, "admission-form", "fee reminders");
    crm.add_fee(a, "2026-11", 1500.0);
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    println!("SarthiDesk UI http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 2048]; let _ = s.read(&mut buf);
            let (contacts, opted, unread, fees) = crm.dashboard();
            let cost = cost_preview(100, Category::Utility, 0);
            let body = format!("<!doctype html><html><head><meta charset=utf-8><title>SarthiDesk</title>\
<style>body{{font-family:system-ui;margin:2rem;background:#fff8ec}}</style></head><body>\
<h1>SarthiDesk — school + institute WhatsApp CRM (Rust)</h1>\
<p>Contacts {contacts} · Opted in {opted} · Unread {unread} · Fees due ₹{fees}</p>\
<p>Cost before send: 100 utility = ₹{} incl GST</p></body></html>", cost.total_inr);
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("demo") => demo(),
        Some("cost") => {
            let count: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1000);
            let cat = Category::parse(args.get(3).map(|s| s.as_str()).unwrap_or("marketing")).unwrap();
            let p = cost_preview(count, cat, 0);
            println!("{} {}: billable={} subtotal=₹{} total_incl_gst=₹{}", count, cat.name(), p.billable, p.subtotal_inr, p.total_inr);
        }
        Some("serve") => serve(args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8765)),
        _ => println!("SarthiDesk v0.1.0 (Rust)\nUsage: sarthidesk demo | cost <count> <category> | serve [port]  (demo includes automation rules)"),
    }
}
