//! SarthiDesk core — institute-first WhatsApp CRM, clean-room original.
//! Architecture patterns learned from reading wacrm (MIT) as text:
//! contacts/tags, conversations/messages, templates, pipelines/deals,
//! broadcasts/recipients, opt-in + STOP, cost-before-send. No copied code.
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Category { Marketing, Utility, Authentication, Service }
impl Category {
    pub fn rate_inr(&self) -> f64 { // India, verified 2026-12-30, +GST
        match self { Category::Marketing => 0.8631, _ => 0.115 }
    }
    pub fn parse(s: &str) -> Result<Category, String> {
        match s { "marketing" => Ok(Category::Marketing), "utility" => Ok(Category::Utility),
            "authentication" => Ok(Category::Authentication), "service" => Ok(Category::Service),
            _ => Err(format!("unknown category {s}")) }
    }
    pub fn name(&self) -> &'static str {
        match self { Category::Marketing => "marketing", Category::Utility => "utility",
            Category::Authentication => "authentication", Category::Service => "service" }
    }
}

#[derive(Debug, Clone)]
pub struct CostPreview { pub count: usize, pub billable: usize, pub subtotal_inr: f64, pub total_inr: f64 }
pub fn cost_preview(count: usize, category: Category, free_service_remaining: usize) -> CostPreview {
    let billable = if category == Category::Service { count.saturating_sub(free_service_remaining) } else { count };
    let subtotal = (billable as f64 * category.rate_inr() * 100.0).round() / 100.0;
    CostPreview { count, billable, subtotal_inr: subtotal, total_inr: (subtotal * 1.18 * 100.0).round() / 100.0 }
}

pub const STAGES: [&str; 5] = ["enquiry", "demo", "admitted", "fee_due", "paid"];

#[derive(Clone, Debug)]
pub struct Contact { pub id: usize, pub name: String, pub phone: String, pub tags: Vec<String>,
    pub student: String, pub class_name: String, pub opted_in: bool }
#[derive(Clone, Debug)]
pub struct LedgerEntry { pub contact_id: usize, pub action: String, pub source: String, pub wording: String, pub at: u64 }
#[derive(Clone, Debug)]
pub struct Conversation { pub id: usize, pub contact_id: usize, pub assignee: String,
    pub status: String, pub last_inbound: u64, pub unread: usize }
#[derive(Clone, Debug)]
pub struct Template { pub id: usize, pub name: String, pub category: Category, pub body: String, pub status: String }
#[derive(Clone, Debug)]
pub struct Fee { pub id: usize, pub contact_id: usize, pub month: String, pub amount_inr: f64, pub paid: bool }
#[derive(Clone, Debug)]
pub struct Deal { pub id: usize, pub contact_id: usize, pub title: String, pub stage: String }

pub trait Adapter {
    fn send_template(&mut self, phone: &str, template: &str, params: &[String]) -> Result<String, String>;
    fn send_text(&mut self, phone: &str, text: &str) -> Result<String, String>;
}
#[derive(Default)]
pub struct MockAdapter { pub sent: Vec<String> }
impl Adapter for MockAdapter {
    fn send_template(&mut self, phone: &str, template: &str, params: &[String]) -> Result<String, String> {
        self.sent.push(format!("template {template} -> {phone} {:?}", params));
        Ok(format!("mock-{}", self.sent.len()))
    }
    fn send_text(&mut self, phone: &str, text: &str) -> Result<String, String> {
        self.sent.push(format!("text -> {phone}: {text}"));
        Ok(format!("mock-{}", self.sent.len()))
    }
}
/// Official WhatsApp Cloud API. Credentials from env ONLY.
/// Zero-dep build: builds the exact payload; HTTPS transport arrives with
/// the TLS milestone (or a sidecar). Never hardcode or log the token.
pub struct CloudApiAdapter { pub version: String }
impl CloudApiAdapter {
    pub fn new() -> Self { Self { version: "v21.0".into() } }
    fn creds(&self) -> Result<(String, String), String> {
        match (std::env::var("WHATSAPP_TOKEN"), std::env::var("WHATSAPP_PHONE_NUMBER_ID")) {
            (Ok(t), Ok(p)) if !t.is_empty() && !p.is_empty() => Ok((t, p)),
            _ => Err("Set WHATSAPP_TOKEN and WHATSAPP_PHONE_NUMBER_ID env vars (Meta app dashboard).".into()),
        }
    }
    pub fn template_payload(&self, phone: &str, template: &str, params: &[String]) -> String {
        let ps: Vec<String> = params.iter().map(|p| format!("{{\"type\":\"text\",\"text\":\"{}\"}}", esc(p))).collect();
        format!("{{\"messaging_product\":\"whatsapp\",\"to\":\"{}\",\"type\":\"template\",\"template\":{{\"name\":\"{}\",\"language\":{{\"code\":\"en\"}},\"components\":[{{\"type\":\"body\",\"parameters\":[{}]}}]}}}}",
            phone.trim_start_matches('+'), esc(template), ps.join(","))
    }
}
impl Adapter for CloudApiAdapter {
    fn send_template(&mut self, phone: &str, template: &str, params: &[String]) -> Result<String, String> {
        let (_token, _phone_id) = self.creds()?;
        let _payload = self.template_payload(phone, template, params);
        Err("HTTPS transport not in zero-dep v0.1; payload built and credentials verified. Use MockAdapter locally.".into())
    }
    fn send_text(&mut self, _phone: &str, _text: &str) -> Result<String, String> {
        let _ = self.creds()?;
        Err("HTTPS transport not in zero-dep v0.1.".into())
    }
}
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub struct Crm {
    pub contacts: Vec<Contact>, pub ledger: Vec<LedgerEntry>,
    pub conversations: Vec<Conversation>, pub templates: Vec<Template>,
    pub fees: Vec<Fee>, pub deals: Vec<Deal>, pub audit: Vec<String>, pub rules: Vec<Rule>, pub attendance: Vec<Attendance>, pub sections: HashMap<usize,String>,
    next_id: usize,
}
impl Default for Crm { fn default() -> Self { Self::new() } }
impl Crm {
    pub fn new() -> Self { Crm { contacts: vec![], ledger: vec![], conversations: vec![],
        templates: vec![], fees: vec![], deals: vec![], audit: vec![], rules: vec![], attendance: vec![], sections: HashMap::new(), next_id: 1 } }
    fn id(&mut self) -> usize { let i = self.next_id; self.next_id += 1; i }

    pub fn add_contact(&mut self, name: &str, phone: &str, tags: Vec<String>, student: &str, class_name: &str) -> usize {
        let id = self.id();
        self.contacts.push(Contact { id, name: name.into(), phone: phone.into(), tags,
            student: student.into(), class_name: class_name.into(), opted_in: false });
        id
    }
    pub fn contact(&self, id: usize) -> Option<&Contact> { self.contacts.iter().find(|c| c.id == id) }
    pub fn record_opt_in(&mut self, cid: usize, source: &str, wording: &str) {
        if let Some(c) = self.contacts.iter_mut().find(|c| c.id == cid) { c.opted_in = true; }
        self.ledger.push(LedgerEntry { contact_id: cid, action: "opt_in".into(), source: source.into(), wording: wording.into(), at: now() });
    }
    pub fn record_opt_out(&mut self, cid: usize, source: &str) {
        if let Some(c) = self.contacts.iter_mut().find(|c| c.id == cid) { c.opted_in = false; }
        self.ledger.push(LedgerEntry { contact_id: cid, action: "opt_out".into(), source: source.into(), wording: String::new(), at: now() });
    }
    pub fn handle_inbound(&mut self, phone: &str, body: &str) -> usize {
        let cid = match self.contacts.iter().find(|c| c.phone == phone) {
            Some(c) => c.id, None => self.add_contact(phone, phone, vec![], "", ""),
        };
        let conv_id = match self.conversations.iter().find(|v| v.contact_id == cid) {
            Some(v) => v.id,
            None => { let id = self.id(); self.conversations.push(Conversation { id, contact_id: cid,
                assignee: String::new(), status: "open".into(), last_inbound: 0, unread: 0 }); id }
        };
        if let Some(v) = self.conversations.iter_mut().find(|v| v.id == conv_id) {
            v.last_inbound = now(); v.unread += 1;
        }
        if ["STOP", "UNSUBSCRIBE", "BAND KARO", "BAND"].contains(&body.trim().to_uppercase().as_str()) {
            self.record_opt_out(cid, "STOP"); self.audit.push(format!("stop {phone}"));
        }
        conv_id
    }
    pub fn assign(&mut self, conv_id: usize, who: &str) {
        if let Some(v) = self.conversations.iter_mut().find(|v| v.id == conv_id) { v.assignee = who.into(); }
    }
    pub fn mark_read(&mut self, conv_id: usize) {
        if let Some(v) = self.conversations.iter_mut().find(|v| v.id == conv_id) { v.unread = 0; }
    }
    pub fn in_service_window(&self, contact_id: usize) -> bool {
        self.conversations.iter().find(|v| v.contact_id == contact_id)
            .map(|v| v.last_inbound > 0 && now() - v.last_inbound < 24 * 3600).unwrap_or(false)
    }
    pub fn create_template(&mut self, name: &str, category: Category, body: &str) -> usize {
        let id = self.id();
        self.templates.push(Template { id, name: name.into(), category, body: body.into(), status: "draft".into() });
        id
    }
    pub fn render_template(&self, tid: usize, params: &[String]) -> Result<String, String> {
        let t = self.templates.iter().find(|t| t.id == tid).ok_or("template not found")?;
        let mut out = t.body.clone();
        for (i, p) in params.iter().enumerate() { out = out.replace(&format!("{{{{{}}}}}", i + 1), p); }
        if out.contains("{{") { return Err("missing template params".into()); }
        Ok(out)
    }
    pub fn add_fee(&mut self, contact_id: usize, month: &str, amount_inr: f64) -> usize {
        let id = self.id();
        self.fees.push(Fee { id, contact_id, month: month.into(), amount_inr, paid: false }); id
    }
    pub fn fee_reminder_preview(&self, tid: usize) -> (usize, usize, CostPreview) {
        let t = self.templates.iter().find(|t| t.id == tid).unwrap();
        let due: Vec<&Fee> = self.fees.iter().filter(|f| !f.paid).collect();
        let ok = due.iter().filter(|f| self.contact(f.contact_id).map(|c| c.opted_in).unwrap_or(false)).count();
        (ok, due.len() - ok, cost_preview(ok, t.category, 0))
    }
    pub fn send_fee_reminders(&mut self, tid: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        let t = self.templates.iter().find(|t| t.id == tid).ok_or("template not found")?.clone();
        let due: Vec<Fee> = self.fees.iter().filter(|f| !f.paid).cloned().collect();
        let mut sent = 0;
        for f in due {
            if let Some(c) = self.contact(f.contact_id).cloned() {
                if c.opted_in {
                    adapter.send_template(&c.phone, &t.name, &[c.name.clone(), format!("{}", f.amount_inr)])?;
                    sent += 1;
                }
            }
        }
        self.audit.push(format!("fee_reminders_sent {sent}"));
        Ok(sent)
    }
    pub fn create_deal(&mut self, contact_id: usize, title: &str) -> usize {
        let id = self.id();
        self.deals.push(Deal { id, contact_id, title: title.into(), stage: STAGES[0].into() }); id
    }
    pub fn move_deal(&mut self, deal_id: usize, stage: &str) -> Result<(), String> {
        let idx = STAGES.iter().position(|s| *s == stage).ok_or("unknown stage")?;
        let d = self.deals.iter_mut().find(|d| d.id == deal_id).ok_or("deal not found")?;
        let cur = STAGES.iter().position(|s| *s == d.stage).unwrap();
        if idx != cur + 1 { return Err(format!("move one stage at a time: {} -> {}", d.stage, STAGES[cur + 1])); }
        d.stage = stage.into(); Ok(())
    }
    pub fn pipeline_counts(&self) -> HashMap<String, usize> {
        let mut m: HashMap<String, usize> = STAGES.iter().map(|s| (s.to_string(), 0)).collect();
        for d in &self.deals { *m.get_mut(&d.stage).unwrap() += 1; } m
    }
    pub fn broadcast_preview(&self, tid: usize, daily_limit: usize, sent_today: usize) -> (usize, bool, String, CostPreview) {
        let t = self.templates.iter().find(|t| t.id == tid).unwrap();
        let recipients = self.contacts.iter().filter(|c| c.opted_in).count();
        let allowed = recipients + sent_today <= daily_limit;
        let reason = if allowed { String::new() } else { format!("exceeds daily limit {daily_limit} (quality/messaging tier)") };
        (recipients, allowed, reason, cost_preview(recipients, t.category, 0))
    }
    pub fn send_broadcast(&mut self, tid: usize, daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        let (_n, allowed, reason, _c) = self.broadcast_preview(tid, daily_limit, 0);
        if !allowed { return Err(reason); }
        let t = self.templates.iter().find(|t| t.id == tid).unwrap().clone();
        let phones: Vec<String> = self.contacts.iter().filter(|c| c.opted_in).map(|c| c.phone.clone()).collect();
        let mut sent = 0;
        for p in phones { adapter.send_template(&p, &t.name, &[])?; sent += 1; }
        self.audit.push(format!("broadcast_sent {sent}"));
        Ok(sent)
    }
    pub fn dashboard(&self) -> (usize, usize, usize, f64) {
        (self.contacts.len(), self.contacts.iter().filter(|c| c.opted_in).count(),
         self.conversations.iter().map(|v| v.unread).sum(),
         self.fees.iter().filter(|f| !f.paid).map(|f| f.amount_inr).sum())
    }
    /// Persistence: simple TSV snapshot (zero-dep). SQLite via rusqlite later.
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let mut s = String::new();
        for c in &self.contacts { s += &format!("contact\t{}\t{}\t{}\t{}\t{}\t{}\n", c.id, c.name, c.phone, c.student, c.class_name, c.opted_in); }
        for f in &self.fees { s += &format!("fee\t{}\t{}\t{}\t{}\t{}\n", f.id, f.contact_id, f.month, f.amount_inr, f.paid); }
        for d in &self.deals { s += &format!("deal\t{}\t{}\t{}\t{}\n", d.id, d.contact_id, d.title, d.stage); }
        std::fs::write(path, s)
    }
    pub fn load(path: &str) -> std::io::Result<Crm> {
        let mut crm = Crm::new();
        for line in std::fs::read_to_string(path)?.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            match p[0] {
                "contact" => { let id: usize = p[1].parse().unwrap_or(0);
                    crm.contacts.push(Contact { id, name: p[2].into(), phone: p[3].into(), tags: vec![],
                        student: p[4].into(), class_name: p[5].into(), opted_in: p[6] == "true" });
                    crm.next_id = crm.next_id.max(id + 1); }
                "fee" => crm.fees.push(Fee { id: p[1].parse().unwrap_or(0), contact_id: p[2].parse().unwrap_or(0),
                    month: p[3].into(), amount_inr: p[4].parse().unwrap_or(0.0), paid: p[5] == "true" }),
                "deal" => crm.deals.push(Deal { id: p[1].parse().unwrap_or(0), contact_id: p[2].parse().unwrap_or(0),
                    title: p[3].into(), stage: p[4].into() }),
                _ => {}
            }
        }
        Ok(crm)
    }
}

// ---- Automation rules engine (integrated, zero-dep) ----
#[derive(Clone, Debug, PartialEq)]
pub enum Trigger { FeeDue, StageChanged(String), Keyword(String), Stop, PaymentMarked, AbsentMarked, HomeworkAssigned, ExamScheduled, PtmScheduled, EmergencyClosure, TransportDelay }
#[derive(Clone, Debug, PartialEq)]
pub enum Action { SendTemplate(String), MovePipeline(String), Assign(String), Tag(String) }
#[derive(Clone, Debug)]
pub struct Rule { pub id: usize, pub name: String, pub trigger: Trigger, pub action: Action, pub enabled: bool }
#[derive(Clone, Debug)]
pub enum Event { FeeDue(usize), StageChanged(usize, String), Keyword(usize, String), Stop(usize), PaymentMarked(usize), AbsentMarked(usize), HomeworkAssigned(usize), ExamScheduled(usize), PtmScheduled(usize), EmergencyClosure(usize), TransportDelay(usize) }
impl Event {
    fn contact_id(&self) -> usize { match self { Event::FeeDue(c)|Event::StageChanged(c,_)|Event::Keyword(c,_)|Event::Stop(c)|Event::PaymentMarked(c)|Event::AbsentMarked(c)|Event::HomeworkAssigned(c)|Event::ExamScheduled(c)|Event::PtmScheduled(c)|Event::EmergencyClosure(c)|Event::TransportDelay(c) => *c } }
    fn matches(&self, t: &Trigger) -> bool { match (self, t) {
        (Event::FeeDue(_), Trigger::FeeDue) => true,
        (Event::StageChanged(_, s), Trigger::StageChanged(w)) => s == w,
        (Event::Keyword(_, k), Trigger::Keyword(w)) => k.trim().eq_ignore_ascii_case(w),
        (Event::Stop(_), Trigger::Stop) => true,
        (Event::PaymentMarked(_), Trigger::PaymentMarked) => true,
        (Event::AbsentMarked(_), Trigger::AbsentMarked) => true,
        (Event::HomeworkAssigned(_), Trigger::HomeworkAssigned) => true,
        (Event::ExamScheduled(_), Trigger::ExamScheduled) => true,
        (Event::PtmScheduled(_), Trigger::PtmScheduled) => true,
        (Event::EmergencyClosure(_), Trigger::EmergencyClosure) => true,
        (Event::TransportDelay(_), Trigger::TransportDelay) => true,
        _ => false } }
}
impl Crm {
    pub fn add_rule(&mut self, name: &str, trigger: Trigger, action: Action) -> usize {
        let id = self.id(); self.rules.push(Rule { id, name: name.into(), trigger, action, enabled: true }); id
    }
    /// Run enabled rules matching the event. SendTemplate respects opt-in.
    /// Returns human-readable executed actions; also appended to audit.
    pub fn run_automations(&mut self, event: &Event, adapter: &mut dyn Adapter) -> Vec<String> {
        let cid = event.contact_id();
        if let Event::Stop(_) = event { self.record_opt_out(cid, "STOP-automation"); }
        let rules: Vec<Rule> = self.rules.iter().filter(|r| r.enabled && event.matches(&r.trigger)).cloned().collect();
        let mut done = vec![];
        for r in rules {
            let msg = match &r.action {
                Action::SendTemplate(tname) => match self.contact(cid).cloned() {
                    Some(c) if c.opted_in => match adapter.send_template(&c.phone, tname, &[c.name.clone()]) {
                        Ok(_) => format!("rule '{}' sent template {tname} to {}", r.name, c.phone),
                        Err(e) => format!("rule '{}' send failed: {e}", r.name) },
                    _ => format!("rule '{}' skipped send: no opt-in", r.name) },
                Action::MovePipeline(stage) => {
                    let deal = self.deals.iter().find(|d| d.contact_id == cid).map(|d| d.id);
                    match deal { Some(d) => match self.move_deal(d, stage) {
                        Ok(()) => format!("rule '{}' moved deal {d} to {stage}", r.name),
                        Err(e) => format!("rule '{}' move skipped: {e}", r.name) },
                        None => format!("rule '{}' move skipped: no deal", r.name) } },
                Action::Assign(who) => {
                    if let Some(v) = self.conversations.iter_mut().find(|v| v.contact_id == cid) { v.assignee = who.clone(); }
                    format!("rule '{}' assigned to {who}", r.name) },
                Action::Tag(tag) => {
                    if let Some(c) = self.contacts.iter_mut().find(|c| c.id == cid) {
                        if !c.tags.contains(tag) { c.tags.push(tag.clone()); } }
                    format!("rule '{}' tagged {tag}", r.name) },
            };
            self.audit.push(format!("automation {msg}")); done.push(msg);
        }
        done
    }
    pub fn mark_fee_paid(&mut self, fee_id: usize, adapter: &mut dyn Adapter) -> Vec<String> {
        let cid = self.fees.iter().find(|f| f.id == fee_id).map(|f| f.contact_id);
        if let Some(f) = self.fees.iter_mut().find(|f| f.id == fee_id) { f.paid = true; }
        match cid { Some(c) => self.run_automations(&Event::PaymentMarked(c), adapter), None => vec![] }
    }
}

// ---- School workflows (schools + coaching institutes) ----
// Researched 2026-12-30 vs Indian school ERPs: absence alerts, homework,
// exam/PTM reminders, transport delay, emergency closure, fee receipts,
// class/section circulars are the daily parent-communication load.
// Safeguarding: parent opt-in only, STOP honoured, no student numbers
// messaged directly by default, emergency needs explicit confirmation.
#[derive(Clone, Debug)]
pub struct Attendance { pub contact_id: usize, pub date: String, pub present: bool }
impl Crm {
    pub fn set_section(&mut self, cid: usize, section: &str) { self.sections.insert(cid, section.into()); }
    pub fn section_of(&self, cid: usize) -> &str { self.sections.get(&cid).map(|s| s.as_str()).unwrap_or("") }
    /// Opted-in parents of a class, optionally one section (e.g. "9","B").
    pub fn class_recipients(&self, class_name: &str, section: Option<&str>) -> Vec<Contact> {
        self.contacts.iter().filter(|c| c.opted_in && c.class_name == class_name
            && section.map(|s| self.section_of(c.id) == s).unwrap_or(true)).cloned().collect()
    }
    pub fn seed_school_templates(&mut self) {
        for (name, body) in [
            ("absence_alert", "Namaste {{1}}, {{2}} aaj school mein absent marked hai. Galti ho to class teacher ko batayein."),
            ("homework_notice", "Namaste {{1}}, {{2}} ka homework: {{3}}. Kal tak complete karein."),
            ("exam_reminder", "Namaste {{1}}, {{2}} ka exam {{3}} ko hai. Admit card saath layein."),
            ("ptm_reminder", "Namaste {{1}}, PTM {{2}} ko {{3}} baje hai. Aapki upasthiti zaroori hai."),
            ("transport_delay", "Namaste {{1}}, bus route {{2}} aaj {{3}} minute late hai. Dhanyavaad."),
            ("emergency_closure", "Namaste {{1}}, school aaj band rahega: {{2}}. Surakshit rahein."),
            ("fee_receipt", "Namaste {{1}}, fees ₹{{2}} mil gayi. Dhanyavaad."),
        ] { if !self.templates.iter().any(|t| t.name == name) { self.create_template(name, Category::Utility, body); } }
    }
    fn template_by_name(&self, name: &str) -> Option<Template> { self.templates.iter().find(|t| t.name == name).cloned() }
    /// Mark attendance; absent + opted-in parent gets absence_alert same morning.
    pub fn mark_attendance(&mut self, cid: usize, date: &str, present: bool, adapter: &mut dyn Adapter) -> Result<bool, String> {
        self.attendance.push(Attendance { contact_id: cid, date: date.into(), present });
        if present { return Ok(false); }
        let mut sent = false;
        if let Some(c) = self.contact(cid).cloned() {
            if c.opted_in {
                if let Some(t) = self.template_by_name("absence_alert") {
                    adapter.send_template(&c.phone, &t.name, &[c.name.clone(), c.student.clone()])?; sent = true;
                }
            }
        }
        self.audit.push(format!("absent {cid} {date} alert_sent={sent}"));
        let _ = self.run_automations(&Event::AbsentMarked(cid), adapter);
        Ok(sent)
    }
    pub fn consecutive_absences(&self, cid: usize) -> usize {
        self.attendance.iter().rev().filter(|a| a.contact_id == cid).take_while(|a| !a.present).count()
    }
    /// Class/section circular (homework, exam, PTM, notices) with guardrails.
    pub fn send_class_notice(&mut self, class_name: &str, section: Option<&str>, template: &str,
        params: &[String], daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        let recips = self.class_recipients(class_name, section);
        if recips.len() > daily_limit { return Err(format!("exceeds daily limit {daily_limit} (quality/messaging tier)")); }
        let mut sent = 0;
        for c in &recips {
            let mut ps = vec![c.name.clone(), c.student.clone()]; ps.extend(params.iter().cloned());
            adapter.send_template(&c.phone, template, &ps)?; sent += 1;
        }
        self.audit.push(format!("class_notice {class_name}/{:?} {template} sent={sent}", section));
        Ok(sent)
    }
    pub fn homework_notice(&mut self, class_name: &str, section: Option<&str>, homework: &str, daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        self.send_class_notice(class_name, section, "homework_notice", &[homework.into()], daily_limit, adapter)
    }
    pub fn exam_reminder(&mut self, class_name: &str, section: Option<&str>, when: &str, daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        self.send_class_notice(class_name, section, "exam_reminder", &[when.into()], daily_limit, adapter)
    }
    pub fn ptm_reminder(&mut self, class_name: &str, section: Option<&str>, date: &str, time: &str, daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        self.send_class_notice(class_name, section, "ptm_reminder", &[date.into(), time.into()], daily_limit, adapter)
    }
    /// Bus delay to parents tagged route:<name>, opted-in only.
    pub fn transport_delay_notice(&mut self, route: &str, minutes: u32, adapter: &mut dyn Adapter) -> Result<usize, String> {
        let tag = format!("route:{route}");
        let recips: Vec<Contact> = self.contacts.iter().filter(|c| c.opted_in && c.tags.contains(&tag)).cloned().collect();
        let mut sent = 0;
        for c in &recips { adapter.send_template(&c.phone, "transport_delay", &[c.name.clone(), route.into(), minutes.to_string()])?; sent += 1; }
        self.audit.push(format!("transport_delay {route} {minutes}m sent={sent}"));
        Ok(sent)
    }
    /// Emergency closure: explicit confirmation required, opted-in only, limit enforced.
    pub fn emergency_closure(&mut self, reason: &str, confirmed: bool, daily_limit: usize, adapter: &mut dyn Adapter) -> Result<usize, String> {
        if !confirmed { return Err("emergency closure needs explicit confirmation".into()); }
        let recips: Vec<Contact> = self.contacts.iter().filter(|c| c.opted_in).cloned().collect();
        if recips.len() > daily_limit { return Err(format!("exceeds daily limit {daily_limit} (quality/messaging tier)")); }
        let mut sent = 0;
        for c in &recips { adapter.send_template(&c.phone, "emergency_closure", &[c.name.clone(), reason.into()])?; sent += 1; }
        self.audit.push(format!("emergency_closure '{reason}' sent={sent}"));
        Ok(sent)
    }
    pub fn send_fee_receipt(&mut self, fee_id: usize, adapter: &mut dyn Adapter) -> Result<bool, String> {
        let fee = self.fees.iter().find(|f| f.id == fee_id).cloned().ok_or("fee not found")?;
        if !fee.paid { return Err("fee not paid yet".into()); }
        match self.contact(fee.contact_id).cloned() {
            Some(c) if c.opted_in => { adapter.send_template(&c.phone, "fee_receipt", &[c.name.clone(), format!("{}", fee.amount_inr)])?; Ok(true) }
            _ => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seeded() -> (Crm, usize) {
        let mut crm = Crm::new();
        let a = crm.add_contact("Asha", "+919999900001", vec!["class-9".into()], "Adil", "9");
        (crm, a)
    }
    #[test] fn optin_ledger_and_stop() {
        let (mut crm, a) = seeded();
        assert!(!crm.contact(a).unwrap().opted_in);
        crm.record_opt_in(a, "admission-form", "fee reminders");
        assert!(crm.contact(a).unwrap().opted_in);
        crm.handle_inbound("+919999900001", "STOP");
        assert!(!crm.contact(a).unwrap().opted_in);
        let actions: Vec<&str> = crm.ledger.iter().map(|e| e.action.as_str()).collect();
        assert_eq!(actions, ["opt_in", "opt_out"]);
    }
    #[test] fn inbox_window_unread() {
        let (mut crm, a) = seeded();
        let conv = crm.handle_inbound("+919999900001", "Fees kab deni hai?");
        assert_eq!(crm.conversations[0].unread, 1);
        assert!(crm.in_service_window(a));
        crm.assign(conv, "Md"); crm.mark_read(conv);
        assert_eq!(crm.conversations[0].unread, 0);
    }
    #[test] fn cost_india() {
        let p = cost_preview(1000, Category::Marketing, 0);
        assert_eq!(p.subtotal_inr, 863.10); assert_eq!(p.total_inr, 1018.46);
        let s = cost_preview(1500, Category::Service, 1000);
        assert_eq!(s.billable, 500); assert_eq!(s.subtotal_inr, 57.50);
    }
    #[test] fn template_render() {
        let (mut crm, _) = seeded();
        let t = crm.create_template("fee_reminder", Category::Utility, "Namaste {{1}}, fees ₹{{2}} due hai.");
        assert_eq!(crm.render_template(t, &["Asha".into(), "1500".into()]).unwrap(),
                   "Namaste Asha, fees ₹1500 due hai.");
        assert!(Category::parse("spam").is_err());
    }
    #[test] fn fee_reminders_optin_only() {
        let (mut crm, a) = seeded();
        let b = crm.add_contact("NoConsent", "+919999900003", vec![], "X", "9");
        crm.record_opt_in(a, "form", "fee reminders");
        crm.add_fee(a, "2026-11", 1500.0); crm.add_fee(b, "2026-11", 1500.0);
        let t = crm.create_template("fee_reminder", Category::Utility, "Namaste {{1}}, fees ₹{{2}}");
        let (recipients, skipped, _) = crm.fee_reminder_preview(t);
        assert_eq!((recipients, skipped), (1, 1));
        let mut mock = MockAdapter::default();
        assert_eq!(crm.send_fee_reminders(t, &mut mock).unwrap(), 1);
        assert_eq!(mock.sent.len(), 1);
    }
    #[test] fn pipeline_one_stage_at_a_time() {
        let (mut crm, a) = seeded();
        let d = crm.create_deal(a, "Class 10 admission");
        crm.move_deal(d, "demo").unwrap(); crm.move_deal(d, "admitted").unwrap();
        assert_eq!(crm.pipeline_counts()["admitted"], 1);
        assert!(crm.move_deal(d, "paid").is_err());
    }
    #[test] fn broadcast_guardrails() {
        let mut crm = Crm::new();
        for i in 0..3 {
            let c = crm.add_contact(&format!("P{i}"), &format!("+91999990001{i}"), vec![], "", "");
            if i < 2 { crm.record_opt_in(c, "form", "updates"); }
        }
        let t = crm.create_template("holiday", Category::Marketing, "Holiday tomorrow");
        let (n, allowed, _, _) = crm.broadcast_preview(t, 250, 0);
        assert_eq!(n, 2); assert!(allowed);
        let (_, allowed2, reason, _) = crm.broadcast_preview(t, 1, 0);
        assert!(!allowed2); assert!(reason.contains("daily limit"));
        let mut mock = MockAdapter::default();
        assert!(crm.send_broadcast(t, 1, &mut mock).is_err());
    }
    #[test] fn cloud_adapter_env_only() {
        std::env::remove_var("WHATSAPP_TOKEN"); std::env::remove_var("WHATSAPP_PHONE_NUMBER_ID");
        let mut cloud = CloudApiAdapter::new();
        assert!(cloud.send_template("+919999900001", "fee_reminder", &[]).is_err());
        assert!(cloud.template_payload("+919999900001", "fee_reminder", &["Asha".into()]).contains("\"to\":\"919999900001\""));
    }
    #[test] fn dashboard_and_persistence() {
        let (mut crm, a) = seeded();
        crm.record_opt_in(a, "form", "x"); crm.add_fee(a, "2026-11", 1500.0);
        assert_eq!(crm.dashboard(), (1, 1, 0, 1500.0));
        let path = std::env::temp_dir().join("sarthidesk-test.tsv");
        crm.save(path.to_str().unwrap()).unwrap();
        let loaded = Crm::load(path.to_str().unwrap()).unwrap();
        assert_eq!(loaded.contacts.len(), 1); assert_eq!(loaded.fees.len(), 1);
        assert!(loaded.contacts[0].opted_in);
    }

    #[test] fn automation_keyword_sends_template_optin_only() {
        let (mut crm, a) = seeded();
        crm.add_rule("fees keyword", Trigger::Keyword("fees".into()), Action::SendTemplate("fee_reminder".into()));
        let mut mock = MockAdapter::default();
        let skipped = crm.run_automations(&Event::Keyword(a, "FEES".into()), &mut mock);
        assert!(skipped[0].contains("no opt-in")); assert!(mock.sent.is_empty());
        crm.record_opt_in(a, "form", "x");
        let done = crm.run_automations(&Event::Keyword(a, "fees".into()), &mut mock);
        assert!(done[0].contains("sent template")); assert_eq!(mock.sent.len(), 1);
    }
    #[test] fn automation_stage_assign_and_move() {
        let (mut crm, a) = seeded();
        crm.handle_inbound("+919999900001", "admission chahiye");
        let d = crm.create_deal(a, "Class 9");
        crm.add_rule("demo assign", Trigger::StageChanged("demo".into()), Action::Assign("Md".into()));
        crm.add_rule("fee due move", Trigger::FeeDue, Action::MovePipeline("demo".into()));
        let mut mock = MockAdapter::default();
        let done = crm.run_automations(&Event::FeeDue(a), &mut mock);
        assert!(done[0].contains("moved deal")); assert_eq!(crm.deals[0].stage, "demo");
        let _ = d;
        let done2 = crm.run_automations(&Event::StageChanged(a, "demo".into()), &mut mock);
        assert!(done2[0].contains("assigned to Md"));
        assert_eq!(crm.conversations[0].assignee, "Md");
    }
    #[test] fn automation_stop_and_payment_tag() {
        let (mut crm, a) = seeded();
        crm.record_opt_in(a, "form", "x");
        let fee = crm.add_fee(a, "2026-11", 1500.0);
        crm.add_rule("paid tag", Trigger::PaymentMarked, Action::Tag("paid-2026-11".into()));
        let mut mock = MockAdapter::default();
        let done = crm.mark_fee_paid(fee, &mut mock);
        assert!(done[0].contains("tagged")); assert!(crm.fees[0].paid);
        assert!(crm.contact(a).unwrap().tags.contains(&"paid-2026-11".to_string()));
        crm.run_automations(&Event::Stop(a), &mut mock);
        assert!(!crm.contact(a).unwrap().opted_in);
    }
    #[test] fn automation_disabled_rule_never_runs() {
        let (mut crm, a) = seeded();
        let r = crm.add_rule("off", Trigger::FeeDue, Action::Tag("x".into()));
        crm.rules.iter_mut().find(|x| x.id == r).unwrap().enabled = false;
        let mut mock = MockAdapter::default();
        assert!(crm.run_automations(&Event::FeeDue(a), &mut mock).is_empty());
    }

    #[test] fn school_absence_alert_optin_only_and_streak() {
        let (mut crm, a) = seeded(); crm.seed_school_templates();
        let mut mock = MockAdapter::default();
        assert!(!crm.mark_attendance(a, "2026-12-30", false, &mut mock).unwrap()); // no opt-in
        crm.record_opt_in(a, "admission-form", "school alerts");
        assert!(crm.mark_attendance(a, "2026-12-31", false, &mut mock).unwrap());
        assert_eq!(mock.sent.len(), 1); assert!(mock.sent[0].contains("absence_alert"));
        assert_eq!(crm.consecutive_absences(a), 2);
        crm.mark_attendance(a, "2027-01-01", true, &mut mock).unwrap();
        assert_eq!(crm.consecutive_absences(a), 0);
    }
    #[test] fn school_class_section_notice_homework_exam_ptm() {
        let mut crm = Crm::new(); crm.seed_school_templates();
        for (n, sec, opt) in [("A","B",true),("B","B",true),("C","A",true),("D","B",false)] {
            let c = crm.add_contact(n, &format!("+91999990010{n}"), vec![], "Stu", "9");
            crm.set_section(c, sec); if opt { crm.record_opt_in(c, "form", "school alerts"); }
        }
        let mut mock = MockAdapter::default();
        assert_eq!(crm.homework_notice("9", Some("B"), "Maths Ch 5", 250, &mut mock).unwrap(), 2);
        assert_eq!(crm.exam_reminder("9", None, "5 Jan", 250, &mut mock).unwrap(), 3);
        assert_eq!(crm.ptm_reminder("9", Some("A"), "10 Jan", "10:00", 250, &mut mock).unwrap(), 1);
        assert!(crm.homework_notice("9", None, "x", 1, &mut mock).is_err()); // guardrail
    }
    #[test] fn school_emergency_closure_needs_confirmation() {
        let (mut crm, a) = seeded(); crm.seed_school_templates(); crm.record_opt_in(a, "form", "alerts");
        let mut mock = MockAdapter::default();
        assert!(crm.emergency_closure("heavy rain", false, 250, &mut mock).is_err());
        assert!(mock.sent.is_empty());
        assert_eq!(crm.emergency_closure("heavy rain", true, 250, &mut mock).unwrap(), 1);
    }
    #[test] fn school_transport_delay_route_tag_only() {
        let mut crm = Crm::new(); crm.seed_school_templates();
        let a = crm.add_contact("A", "+919999900201", vec!["route:R2".into()], "S", "9");
        let b = crm.add_contact("B", "+919999900202", vec!["route:R5".into()], "T", "9");
        crm.record_opt_in(a, "form", "alerts"); crm.record_opt_in(b, "form", "alerts");
        let mut mock = MockAdapter::default();
        assert_eq!(crm.transport_delay_notice("R2", 20, &mut mock).unwrap(), 1);
        assert!(mock.sent[0].contains("transport_delay"));
    }
    #[test] fn school_fee_receipt_after_payment() {
        let (mut crm, a) = seeded(); crm.seed_school_templates(); crm.record_opt_in(a, "form", "alerts");
        let fee = crm.add_fee(a, "2026-11", 1500.0);
        let mut mock = MockAdapter::default();
        assert!(crm.send_fee_receipt(fee, &mut mock).is_err());
        crm.mark_fee_paid(fee, &mut mock);
        assert!(crm.send_fee_receipt(fee, &mut mock).unwrap());
        assert!(mock.sent.iter().any(|m| m.contains("fee_receipt")));
    }
    #[test] fn school_automation_triggers() {
        let (mut crm, a) = seeded(); crm.seed_school_templates(); crm.record_opt_in(a, "form", "alerts");
        crm.add_rule("absent tag", Trigger::AbsentMarked, Action::Tag("absent-today".into()));
        crm.add_rule("ptm tag", Trigger::PtmScheduled, Action::Tag("ptm-invited".into()));
        let mut mock = MockAdapter::default();
        crm.mark_attendance(a, "2026-12-30", false, &mut mock).unwrap();
        crm.run_automations(&Event::PtmScheduled(a), &mut mock);
        let tags = &crm.contact(a).unwrap().tags;
        assert!(tags.contains(&"absent-today".to_string()) && tags.contains(&"ptm-invited".to_string()));
    }
}
