# Wazuh Telegram

Rust Telegram alert integration for Wazuh. Sends each matching alert to a Telegram chat:

```
🚨 Wazuh Alert — Level 12
Agent: database-01
Rule 40112: Multiple authentication failures followed by a success.

02 10:02:07 db-01 sshd[2746470]: Accepted password for ubuntu from 10.255.242.134 port 39070 ssh2
```

The log line is sent in a code block. A single static binary, no runtime needed on the Wazuh server.

## Build

```bash
cargo build --release
```

Static binary for any Linux server:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

## Run locally

```bash
cargo run --release -- test-alert.json "$TG_CHAT_ID" "https://api.telegram.org/bot${TG_TOKEN}/sendMessage"
```

Arguments:

| Position | Value |
|----------|-------|
| 1 | Alert JSON file (Wazuh passes this) |
| 2 | Telegram chat ID (`<api_key>` in `ossec.conf`) |
| 3 | Telegram API URL (`<hook_url>` in `ossec.conf`) |

Exit code `0` means sent. Errors go to stderr and exit `1`.

## Install on Wazuh

```bash
sudo install -o root -g wazuh -m 750 custom-telegram /var/ossec/integrations/custom-telegram
```

Add to `/var/ossec/etc/ossec.conf` inside `<ossec_config>`:

```xml
<integration>
  <name>custom-telegram</name>
  <hook_url>https://api.telegram.org/bot<TOKEN>/sendMessage</hook_url>
  <api_key><CHAT_ID></api_key>
  <level>10</level>
  <alert_format>json</alert_format>
</integration>
```

Restart and check the logs:

```bash
sudo systemctl restart wazuh-manager
sudo tail -f /var/ossec/logs/integrations.log
```

`<level>` is the minimum alert level sent. Filter by rule or group with `<rule_id>` or `<group>`.

## Telegram setup

1. Message `@BotFather`, send `/newbot`, save the token.
2. Send a message to the bot, then run `curl -s https://api.telegram.org/bot<TOKEN>/getUpdates` and copy `chat.id` (group IDs are negative).

## Test sample

`test-alert.json`:

```json
{"rule":{"id":"40112","level":12,"description":"Multiple authentication failures followed by a success."},"agent":{"name":"database-01"},"full_log":"02 10:02:07 db-01 sshd[2746470]: Accepted password for ubuntu from 10.255.242.134 port 39070 ssh2"}
```

## Troubleshooting

| Symptom | Fix |
|---------|-----|
| `status code 400` | Wrong chat ID or unescaped text; check `integrations.log` |
| `status code 401` | Wrong token in `hook_url` |
| Nothing arrives | Binary must be named `custom-telegram`, owned by `root:wazuh`, mode `750` |
| Connection error | The manager must reach `api.telegram.org` on port 443 |

Never commit the bot token.
