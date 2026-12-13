use serde_json::{json, Value};
use std::{env, fs, process, time::Duration};

const CREDENTIALS_FILE: &str = "/var/ossec/etc/telegram.conf";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn credentials() -> Option<(String, String)> {
    let raw = fs::read_to_string(CREDENTIALS_FILE).ok()?;
    let mut token = None;
    let mut chat = None;
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "TOKEN" => token = Some(v.trim().to_string()),
                "CHAT_ID" => chat = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    Some((token?, chat?))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: custom-telegram <alert_file> [chat_id] [hook_url]");
        process::exit(1);
    }

    let (chat_id, hook_url) = match credentials() {
        Some((token, chat)) => (chat, format!("https://api.telegram.org/bot{token}/sendMessage")),
        None if args.len() >= 4 => (args[2].clone(), args[3].clone()),
        None => {
            eprintln!("no credentials: create {CREDENTIALS_FILE} or pass chat_id and hook_url");
            process::exit(1);
        }
    };

    let raw = fs::read_to_string(&args[1]).unwrap_or_else(|e| {
        eprintln!("read alert: {e}");
        process::exit(1);
    });
    let alert: Value = serde_json::from_str(&raw).unwrap_or_else(|e| {
        eprintln!("parse alert: {e}");
        process::exit(1);
    });

    let level = alert["rule"]["level"].as_i64().unwrap_or(0);
    let id = alert["rule"]["id"].as_str().unwrap_or("n/a");
    let desc = alert["rule"]["description"].as_str().unwrap_or("");
    let agent = alert["agent"]["name"].as_str().unwrap_or("n/a");
    let log: String = alert["full_log"]
        .as_str()
        .unwrap_or("")
        .trim()
        .chars()
        .take(1500)
        .collect();

    let text = format!(
        "🚨 <b>Wazuh Alert — Level {level}</b>\n<b>Agent:</b> {}\n<b>Rule {id}:</b> {}\n<pre><code class=\"language-log\">{}</code></pre>",
        esc(agent),
        esc(desc),
        esc(&log)
    );

    let res = ureq::post(&hook_url)
        .timeout(Duration::from_secs(10))
        .send_json(json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "HTML"
        }));

    if let Err(e) = res {
        eprintln!("telegram: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::esc;

    #[test]
    fn escapes_html() {
        assert_eq!(esc("<a> & b"), "&lt;a&gt; &amp; b");
    }
}
