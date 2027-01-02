//! Stronger coding models on Fenvyr's own service, for people with a paid key. See cloud/.
//!
//! Nothing is sent before you connect with a key, and then only the questions for which
//! a cloud model answers. Passwords and keys found in the text are replaced first, and
//! put back into the answer on this computer.
//!
//! curl makes the connection: Windows, macOS and nearly every Linux have it, and it
//! checks the server's certificate with the system's own list.

use crate::model::Usage;
use crate::proc::{app_dir, helper, tie_to_us, which, Job};
use crate::watchdog;
use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

pub const MODELS: [(&str, &str); 3] = [
    ("cloud/fast", "GLM 4.7 Flash. Quick answers, uses the least of your plan"),
    ("cloud/balanced", "DeepSeek V4.1 Flash. For everyday coding"),
    ("cloud/strong", "GLM 5.3. For hard problems, uses the most of your plan"),
];
/// Used when no model is installed on this computer and none was chosen.
pub const USUAL: &str = MODELS[1].0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Account { address: String, key: String }

fn file() -> PathBuf { app_dir().join("cloud.json") }

pub fn account() -> Option<Account> {
    let a: Account = serde_json::from_str(&std::fs::read_to_string(file()).ok()?).ok()?;
    Account::new(&a.address, &a.key).ok()
}

/// The cloud models that can be used now: none without a key.
pub fn models() -> Value {
    if account().is_none() { return json!([]); }
    MODELS.iter().map(|(name, about)| json!({ "name": name, "about": about })).collect()
}

/// `cloud`, `cloud connect ADDRESS KEY` and `cloud off`.
pub fn command(text: &str) -> Result<Value> {
    let mut words = text.split_whitespace();
    match (words.next(), words.next(), words.next(), words.next()) {
        (None, ..) => {}
        (Some("connect"), Some(address), Some(key), None) => {
            let a = Account::new(address, key)?;
            // Only a key that works is kept.
            let now = a.about()?;
            a.save()?;
            return Ok(a.show(Ok(now)));
        }
        (Some("off"), None, ..) => { if file().exists() { std::fs::remove_file(file()).context("the key could not be removed")?; } }
        _ => bail!("use: cloud, cloud connect ADDRESS KEY or cloud off"),
    }
    Ok(match account() { Some(a) => a.show(a.about()), None => json!({ "connected": false, "models": [] }) })
}

impl Account {
    fn new(address: &str, key: &str) -> Result<Account> {
        static SAFE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:https://[A-Za-z0-9.-]+|http://127\.0\.0\.1)(?::\d{1,5})?$").unwrap());
        static KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^fv_[A-Za-z0-9_-]{43}$").unwrap());
        let address = address.trim_end_matches('/');
        if !SAFE.is_match(address) { bail!("the address must start with https:// and name only the server"); }
        if !KEY.is_match(key) { bail!("that is not a Fenvyr key. It starts with fv_ and has 46 characters"); }
        Ok(Account { address: address.into(), key: key.into() })
    }

    fn save(&self) -> Result<()> {
        std::fs::create_dir_all(app_dir())?;
        let mut o = std::fs::OpenOptions::new();
        o.create(true).write(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        o.open(file())?.write_all(serde_json::to_string_pretty(self)?.as_bytes()).context("the key could not be saved")
    }

    fn show(&self, now: Result<Value>) -> Value {
        let mut v = json!({ "connected": true, "address": self.address, "models": models() });
        match now { Ok(a) => { v["until"] = a["until"].clone(); v["used"] = a["used"].clone(); } Err(e) => v["problem"] = json!(format!("{e:#}")) }
        v
    }

    /// How long the key works, and how much of this month is used.
    fn about(&self) -> Result<Value> {
        let body = self.reach(|way| {
            let (_end, lines) = curl(self.request("/v1/account", None, 20) + way)?;
            let all: Vec<String> = lines.iter().collect();
            let (status, body) = all.split_last().map(|(s, b)| (status(s), b.join("\n"))).unwrap_or_default();
            if status == "200" { Ok(body) } else { Err(failed(status, &body)) }
        }).map_err(anyhow::Error::from)?;
        serde_json::from_str(&body).context("the cloud service gave an answer that cannot be read")
    }

    /// The service has several addresses, and some networks block one of them. curl stays
    /// with the first, so the others are tried here. Only when nothing was sent yet: a
    /// question is never asked twice.
    fn reach<T>(&self, mut one: impl FnMut(&str) -> Result<T, Failed>) -> Result<T, Failed> {
        static GOOD: Mutex<String> = Mutex::new(String::new());
        let first = GOOD.lock().unwrap().clone();
        let mut last = match one(&first) { Err(Failed::Unreached(e)) => e, r => return r };
        for way in std::iter::once(String::new()).chain(self.ways()).filter(|w| *w != first) {
            match one(&way) { Err(Failed::Unreached(e)) => last = e, r => { *GOOD.lock().unwrap() = way; return r; } }
        }
        Err(Failed::Unreached(last))
    }

    /// One line for curl for every address of the service.
    fn ways(&self) -> Vec<String> {
        let Some(host) = self.address.strip_prefix("https://") else { return vec![] };
        let at = if host.contains(':') { host.to_string() } else { format!("{host}:443") };
        let mut all: Vec<IpAddr> = at.to_socket_addrs().map(|a| a.map(|a| a.ip()).collect()).unwrap_or_default();
        all.sort_by_key(|a| a.is_ipv6());
        all.dedup();
        all.iter().map(|a| match a { IpAddr::V4(a) => format!("resolve = \"{at}:{a}\"\n"), IpAddr::V6(a) => format!("resolve = \"{at}:[{a}]\"\n") }).collect()
    }

    /// What curl reads from its input. Arguments would be visible to other programs.
    fn request(&self, path: &str, body: Option<&str>, seconds: u32) -> String {
        let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t"));
        let proto = if self.address.starts_with("https") { "=https" } else { "=http" };
        let mut c = format!("url = {}\nproto = \"{proto}\"\nsilent\nno-buffer\nconnect-timeout = 15\nmax-time = {seconds}\nheader = {}\nwrite-out = \"\\n%{{http_code}} %{{time_appconnect}}\"\n", quote(&format!("{}{path}", self.address)), quote(&format!("Authorization: Bearer {}", self.key)));
        if let Some(b) = body { c += &format!("header = \"Content-Type: application/json\"\nheader = \"Expect:\"\ndata-raw = {}\n", quote(b)); }
        c
    }

    pub fn chat(&self, model: &str, messages: &[(&str, String)], temperature: f32, max_tokens: usize, extra: &Value, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, Usage)> {
        let name = MODELS.iter().map(|m| m.0).find(|m| *m == model).context("there is no such cloud model")?;
        let mut hidden = Hidden::default();
        // What is only true for a model on this computer is left out.
        let messages: Vec<Value> = messages.iter().map(|(r, c)| {
            let c = if *r == "system" { c.replace(" that runs entirely on the user's own computer, without the internet", "").replace(" that runs on the user's own computer", "") } else { hidden.cover(c) };
            json!({ "role": r, "content": c })
        }).collect();
        let mut body = json!({ "model": name, "messages": messages, "temperature": temperature, "max_tokens": max_tokens });
        if !extra["response_format"].is_null() { body["response_format"] = extra["response_format"].clone(); }
        let body = body.to_string();
        let start = Instant::now();
        for wait in [3, 6, 12, 0] {
            watchdog::sent(name, body.len(), hidden.0.len());
            match self.reach(|way| self.answer(way, &body, &hidden, cancel, on)) {
                // Too many questions at once: a repair asks several in a row.
                Err(Failed::Busy(_)) if wait > 0 => for _ in 0..wait * 5 { if cancel.load(Relaxed) { bail!("stopped"); } std::thread::sleep(Duration::from_millis(200)); },
                Err(e) => return Err(e.into()),
                Ok((text, tokens)) => return Ok((text, Usage { tokens, seconds: start.elapsed().as_secs_f64() })),
            }
        }
        unreachable!("the last try always returns")
    }

    fn answer(&self, way: &str, body: &str, hidden: &Hidden, cancel: &AtomicBool, on: &mut dyn FnMut(&str)) -> Result<(String, u64), Failed> {
        let (_end, lines) = curl(self.request("/v1/chat/completions", Some(body), 600) + way)?;
        let (mut out, mut shown, mut tokens, mut done) = (String::new(), 0, 0, false);
        let mut other: Vec<String> = vec![];
        loop {
            if cancel.load(Relaxed) { return Err(anyhow!("stopped").into()); }
            let line = match lines.recv_timeout(Duration::from_millis(200)) { Ok(l) => l, Err(RecvTimeoutError::Timeout) => continue, Err(_) => break };
            let Some(data) = line.strip_prefix("data: ") else { if !line.is_empty() && !line.starts_with(':') { other.push(line); } continue };
            if data == "[DONE]" { done = true; continue; }
            let v: Value = serde_json::from_str(data).unwrap_or_default();
            if let Some(e) = v["error"].as_str() { return Err(anyhow!("{e}").into()); }
            if let Some(n) = v["usage"]["completion_tokens"].as_u64() { tokens = n; }
            let Some(t) = v["choices"][0]["delta"]["content"].as_str() else { continue };
            out.push_str(t);
            // A name that stands for a secret can arrive in pieces. Whole lines never cut one.
            let end = if hidden.0.is_empty() { out.len() } else { out.rfind('\n').map_or(0, |i| i + 1) };
            if end > shown { on(&hidden.uncover(&out[shown..end])); shown = end; }
        }
        let last = other.pop().unwrap_or_default();
        if status(&last) != "200" { return Err(failed(status(&last), &other.join("\n"))); }
        if !done { return Err(anyhow!("the connection ended in the middle of an answer").into()); }
        if shown < out.len() { on(&hidden.uncover(&out[shown..])); }
        let out = hidden.uncover(&out);
        // Otherwise a repair could write the name over the real secret.
        if !hidden.0.is_empty() && out.contains(STANDS_FOR) { return Err(anyhow!("the answer changed a password that was hidden from the cloud, so it is not used").into()); }
        Ok((out, tokens))
    }
}

enum Failed { Busy(anyhow::Error), Unreached(anyhow::Error), Other(anyhow::Error) }
impl From<anyhow::Error> for Failed { fn from(e: anyhow::Error) -> Self { Failed::Other(e) } }
impl From<Failed> for anyhow::Error { fn from(f: Failed) -> Self { match f { Failed::Busy(e) | Failed::Unreached(e) | Failed::Other(e) => e } } }

/// curl ends with the status and the time it took to get a safe connection. Without one,
/// nothing was sent.
fn status(last: &str) -> &str {
    match last.split_once(' ') { Some(("000", t)) if t.trim().parse() == Ok(0.0) => "unreached", Some((s, _)) => s, None => last }
}

fn failed(status: &str, body: &str) -> Failed {
    let e = refused(status, body);
    match status { "429" => Failed::Busy(e), "unreached" => Failed::Unreached(e), _ => Failed::Other(e) }
}

struct Ends(Child, #[allow(dead_code)] Option<Job>);
impl Drop for Ends { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

/// Sends one request. The answer comes line by line, and its last line is the status.
fn curl(request: String) -> Result<(Ends, Receiver<String>)> {
    let mut c = Command::new(which("curl").context("curl is needed for the cloud models. Install it with your package manager")?);
    // `-q` must come first: it leaves your own curl settings out.
    c.args(["-q", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    watchdog::hide_secrets(&mut c);
    helper(&mut c);
    let mut child = c.spawn().context("cannot start curl")?;
    let job = tie_to_us(&child);
    let (mut to, from) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    std::thread::spawn(move || { let _ = to.write_all(request.as_bytes()); });
    // Read on its own thread, so that Stop also works while the model thinks.
    let (tx, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || for l in BufReader::new(from).lines().map_while(|l| l.ok()) { if tx.send(l).is_err() { break; } });
    Ok((Ends(child, job), lines))
}

fn refused(status: &str, body: &str) -> anyhow::Error {
    let said = serde_json::from_str::<Value>(body).ok().and_then(|v| v["error"].as_str().map(|s| s.chars().take(300).collect::<String>()));
    match (status, said) {
        (_, Some(s)) => anyhow!("{s}"),
        ("404", _) => anyhow!("the cloud service does not know this key"),
        ("" | "000" | "unreached", _) => anyhow!("the cloud could not be reached. Check your internet connection. Models on this computer work without it"),
        (s, _) => anyhow!("the cloud service did not answer properly ({s})"),
    }
}

const STANDS_FOR: &str = "FENVYR_HIDDEN";

/// Secrets that were taken out of a question, in the order they were found.
#[derive(Default)]
struct Hidden(Vec<String>);
impl Hidden {
    fn cover(&mut self, text: &str) -> String {
        // In each rule, the group is the secret itself.
        static RULES: LazyLock<Vec<Regex>> = LazyLock::new(|| [
            r"-----BEGIN [A-Z ]*PRIVATE KEY-----([\s\S]+?)-----END",
            r"\b((?:AKIA|ASIA)[A-Z0-9]{16}|gh[pousr]_[A-Za-z0-9]{30,}|github_pat_\w{30,}|glpat-[\w-]{20,}|xox[abprs]-[\w-]{10,}|AIza[\w-]{35}|(?:sk|pk|rk)[-_][\w-]{20,}|npm_[A-Za-z0-9]{30,}|hf_[A-Za-z0-9]{30,}|fv_[\w-]{43}|eyJ[\w-]{10,}\.[\w-]{10,}\.[\w-]{5,})",
            r#"(?i)(?:password|passwd|passphrase|pwd|secret|token|api_?-?key|access_?-?key|private_?-?key|credentials?)\w*["'`]?\s*(?::=|=>|[:=])\s*["'`]([^"'`\s]{6,})["'`]"#,
            r"(?im)^\s*(?:export\s+)?[A-Z0-9_]*(?:PASSWORD|PASSWD|SECRET|TOKEN|API_?KEY|ACCESS_?KEY|PRIVATE_?KEY)[A-Z0-9_]*=([^\s\x22'`(){};]{6,})\s*$",
            r"(?i)\b[a-z][a-z0-9+.-]*://[^\s:/@]+:([^\s:/@]{3,})@",
        ].iter().map(|r| Regex::new(r).unwrap()).collect());
        let mut text = text.to_string();
        for r in RULES.iter() {
            let mut out = String::with_capacity(text.len());
            let mut at = 0;
            for m in r.captures_iter(&text).filter_map(|c| c.get(1)) {
                if m.as_str().contains(STANDS_FOR) { continue; }
                let n = self.0.iter().position(|s| s == m.as_str()).unwrap_or_else(|| { self.0.push(m.as_str().into()); self.0.len() - 1 });
                out += &text[at..m.start()];
                out += &format!("{STANDS_FOR}_{n}_");
                at = m.end();
            }
            out += &text[at..];
            text = out;
        }
        text
    }
    fn uncover(&self, text: &str) -> String { self.0.iter().enumerate().fold(text.to_string(), |t, (n, s)| t.replace(&format!("{STANDS_FOR}_{n}_"), s)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    fn key() -> String { format!("fv_{}", "a".repeat(43)) }

    /// A server on this computer that gives each answer once, and returns what it was asked.
    fn server(answers: Vec<String>) -> (Account, std::thread::JoinHandle<Vec<String>>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let a = Account::new(&format!("http://127.0.0.1:{}", l.local_addr().unwrap().port()), &key()).unwrap();
        let t = std::thread::spawn(move || answers.into_iter().map(|answer| {
            let (mut s, _) = l.accept().unwrap();
            let (mut got, mut b) = (vec![], [0; 4096]);
            loop {
                let n = s.read(&mut b).unwrap();
                got.extend_from_slice(&b[..n]);
                let t = String::from_utf8_lossy(&got);
                let Some((head, body)) = t.split_once("\r\n\r\n") else { continue };
                let long = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length: ").map(|n| n.parse::<usize>().unwrap())).unwrap_or(0);
                if body.len() >= long { break; }
            }
            s.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(got).unwrap()
        }).collect());
        (a, t)
    }
    fn reply(status: &str, body: &str) -> String { format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()) }
    fn ask(a: &Account, text: &str) -> (Result<String>, String) {
        let mut seen = String::new();
        let r = a.chat("cloud/fast", &[("system", "You are Fenvyr, a coding assistant that runs on the user's own computer. Be brief.".into()), ("user", text.into())], 0.1, 50, &json!({ "seed": 1 }), &AtomicBool::new(false), &mut |t| seen.push_str(t));
        (r.map(|r| r.0), seen)
    }

    #[test] fn a_question_goes_out_without_its_secrets_and_comes_back_whole() {
        let pass = ["hunter2", "hunter2"].concat();
        let part = |t: &str| format!("data: {}\n\n", json!({ "choices": [{ "delta": { "content": t } }] }));
        let (a, t) = server(vec![reply("200 OK", &format!("{}: thinking\n\n{}{}data: {{\"usage\":{{\"completion_tokens\":9}}}}\n\ndata: [DONE]\n\n", part("Use \"FENVYR_HID"), part("DEN_0_\" and ü\n"), part("\\ok")))]);
        let (r, seen) = ask(&a, &format!("say \"ü\" \\ \t\r\nlet password = \"{pass}\";"));
        let want = format!("Use \"{pass}\" and ü\n\\ok");
        assert_eq!(r.unwrap(), want);
        assert_eq!(seen, want);
        let sent = t.join().unwrap().remove(0);
        assert!(!sent.contains(&pass) && !sent.contains("own computer") && sent.contains(&format!("Authorization: Bearer {}", key())));
        let body: Value = serde_json::from_str(sent.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body["messages"][1]["content"], "say \"ü\" \\ \t\r\nlet password = \"FENVYR_HIDDEN_0_\";");
        assert!(body["seed"].is_null());
    }
    #[test] fn refusals_are_explained() {
        for (status, body, want) in [("402 Payment Required", r#"{"error":"this key has ended"}"#, "this key has ended"), ("404 Not Found", "Not found\n", "does not know this key"), ("500 Oops", "<html>", "(500)")] {
            let (a, t) = server(vec![reply(status, body)]);
            assert!(format!("{:#}", ask(&a, "hi").0.unwrap_err()).contains(want), "{status}");
            t.join().unwrap();
        }
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert!(ask(&Account::new(&format!("http://127.0.0.1:{free}"), &key()).unwrap(), "hi").0.unwrap_err().to_string().contains("could not be reached"));
    }
    #[test] fn an_answer_that_is_cut_off_or_damages_a_secret_is_not_used() {
        let part = |t: &str| format!("data: {}\n\n", json!({ "choices": [{ "delta": { "content": t } }] }));
        for (body, want) in [(part("half"), "in the middle"), (format!("{}data: [DONE]\n\n", part("FENVYR_HIDDEN_7")), "changed a password")] {
            let (a, t) = server(vec![reply("200 OK", &body)]);
            assert!(ask(&a, &format!("token: '{}'", "x1".repeat(6))).0.unwrap_err().to_string().contains(want));
            t.join().unwrap();
        }
    }
    #[test] fn stop_works_while_the_cloud_is_silent() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let a = Account::new(&format!("http://127.0.0.1:{}", l.local_addr().unwrap().port()), &key()).unwrap();
        let cancel = AtomicBool::new(false);
        let start = Instant::now();
        std::thread::scope(|s| {
            s.spawn(|| { std::thread::sleep(Duration::from_millis(500)); cancel.store(true, Relaxed); });
            assert_eq!(a.chat("cloud/fast", &[("user", "hi".into())], 0.1, 5, &json!({}), &cancel, &mut |_| {}).err().unwrap().to_string(), "stopped");
        });
        assert!(start.elapsed() < Duration::from_secs(5));
    }
    #[test] fn secrets_are_found_and_ordinary_code_is_left_alone() {
        let aws = ["AKIA", "ABCDEFGHIJKLMNOP"].concat();
        let gh = ["ghp_", &"a1".repeat(18)].concat();
        for (text, secret) in [(format!("id {aws} x"), aws.as_str()), (format!("x={gh}"), &gh), ("API_KEY=abc123def".into(), "abc123def"), ("\"apiKey\": \"abc123def\"".into(), "abc123def"), ("postgres://me:pa55word@db/x".into(), "pa55word"), ("-----BEGIN RSA PRIVATE KEY-----\nMIIabc\n-----END".into(), "MIIabc")] {
            let mut h = Hidden::default();
            let c = h.cover(&text);
            assert!(!c.contains(secret) && c.contains(STANDS_FOR), "{c}");
            assert_eq!(h.uncover(&c), text);
        }
        for text in ["let token = next(\"abc\");", "password = input()", "if token == None: pass", "const url = \"https://a.b/c:d\"", "token=next(tokens)"] { assert_eq!(Hidden::default().cover(text), text); }
        // The same secret twice gets the same name, so the code still makes sense.
        let mut h = Hidden::default();
        h.cover("token = 'abcdef1' token = 'abcdef1' token = 'zzzzzz1'");
        assert_eq!(h.0.len(), 2);
    }
    #[test] fn only_a_safe_address_and_a_real_key_are_accepted() {
        for a in ["http://example.com", "https://a.b/path", "https://a.b\"x", "https://me@a.b", "ftp://a", "http://127.0.0.1.evil.com"] { assert!(Account::new(a, &key()).is_err(), "{a}"); }
        assert!(Account::new("https://gate.example.workers.dev/", &key()).is_ok());
        assert!(Account::new("https://a.b", "fv_short").is_err());
    }

    #[test] fn another_address_is_tried_only_when_nothing_was_sent() {
        let a = Account::new("https://127.0.0.1:9", &key()).unwrap();
        assert_eq!(a.ways(), ["resolve = \"127.0.0.1:9:127.0.0.1\"\n"]);
        assert_eq!((status("000 0.000000"), status("000 0.210000"), status("404 0.1"), status("")), ("unreached", "000", "404", ""));
        let mut asked = vec![];
        let r = a.reach(|w| { asked.push(w.to_string()); if w.is_empty() { Err(failed("unreached", "")) } else { Ok(7) } });
        assert!(matches!(r, Ok(7)) && asked.len() == 2, "{asked:?}");
        // The address that worked comes first from then on, and other failures are final.
        let mut n = 0;
        assert!(a.reach(|w| -> Result<(), Failed> { n += 1; assert!(!w.is_empty()); Err(failed("000", "")) }).is_err() && n == 1);
    }
}
