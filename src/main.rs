use serde_json::{json, Value};
use std::{env, fs, process, time::Duration};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: custom-telegram <alert_file> <chat_id> <hook_url>");
        process::exit(1);
    }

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
        "🚨 <b>Wazuh Alert — Level {level}</b>\n<b>Agent:</b> {}\n<b>Rule {id}:</b> {}\n<pre><code>{}</code></pre>",
        esc(agent),
        esc(desc),
        esc(&log)
    );

    let res = ureq::post(&args[3])
        .timeout(Duration::from_secs(10))
        .send_json(json!({
            "chat_id": args[2],
            "text": text,
            "parse_mode": "HTML"
        }));

    if let Err(e) = res {
        eprintln!("telegram: {e}");
        process::exit(1);
    }
}
