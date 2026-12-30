//! Masking of login credentials in what Mokora writes about the game's
//! traffic.
//!
//! The bridge logs every decoded message — to the app log, the per-flow
//! protocol log, and the inspector timeline — and the client's login carries
//! a reusable access token in plain sight (`oauth2Check`, `oauth2Login`).
//! Anyone holding that token can sign in as the player, and logs are exactly
//! what gets pasted into bug reports. So, unless `[privacy]
//! redact_credentials` is off, the *written* copies are masked; the message
//! the bridge dispatches on is never touched.
//!
//! Who the player is goes the same way: the phone number, any e-mail address
//! wherever it sits ([`mask_emails`]), and the account IDs, theirs and the
//! other players'. An ID becomes `account-1`, `account-2`… ([`account_id`]),
//! the same one each time in a run, so it can still be read who did what. The
//! game has more names for an ID than [`IDENTITY_KEYS`] knows: a number seen
//! as one is masked under any name from then on.
//!
//! A frame whose decoded form had something masked also carries the secret
//! in its raw bytes, so capture backends drop those bytes too — see
//! [`crate::bridge::ParseResult::redacted`].
//!
//! The switch is process-wide (an atomic, set from config at startup and on
//! every save) because the bridges that read it are built deep inside the
//! capture backends, which take no config of their own.

use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

static ENABLED: AtomicBool = AtomicBool::new(true);

/// What a masked value is replaced with.
pub const MASK: &str = "***";

/// What a dropped raw frame is recorded as.
pub const RAW_PLACEHOLDER: &str = "[redacted: frame carries login credentials]";

/// Field names whose string values are credentials, as named in the Majsoul
/// protocol (`liqi.proto`): the OAuth access token, account passwords, the
/// per-session tokens that let a holder join as the player, and who they are
/// at Google or Facebook (`uid`, a number elsewhere).
const SECRET_KEYS: &[&str] = &[
    "access_token",
    "password",
    "new_password",
    "old_password",
    "token",
    "connect_token",
    "secure_token",
    "nsa_token",
    "uid",
];

/// Field names that say who a player is: a number or a text, or a list of
/// them. Zero is no one (a computer player) and stays. `account` is also the
/// name of a whole object, which is looked into instead.
const IDENTITY_KEYS: &[&str] = &[
    "account",
    "account_id",
    "account_id_list",
    "account_ids",
    "account_ip",
    "account_list",
    "creator_id",
    "eid",
    "email",
    "from_account_id",
    "match_accounts",
    "owner_id",
    "phone",
    "ready_id_list",
    "ready_list",
    "ready_players",
    "seat_list",
    "send_friend_id",
    "user_id",
];

/// No account ID is smaller: a number below is never taken for one because it
/// was seen as one (a seat, a count).
const SMALLEST_ID: u64 = 100_000;

/// HTTP headers whose whole value is a credential. Recorded HTTP traffic is
/// the game's analytics beacons by default, which carry none; with
/// `[capture.http] record_all` on, everything is recorded, and these are what
/// would put a login into the session file.
const SECRET_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
];

/// A header's value as it may be written down: masked for a
/// credential-carrying header while masking is on, unchanged otherwise.
pub fn header_value(name: &str, value: String) -> String {
    mask_header(enabled(), name, value)
}

fn mask_header(on: bool, name: &str, value: String) -> String {
    let secret = SECRET_HEADERS.iter().any(|h| name.eq_ignore_ascii_case(h));
    if on && secret && !value.is_empty() {
        MASK.to_string()
    } else {
        value
    }
}

/// Follow `[privacy] redact_credentials`.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// A copy of `value` with every credential masked, or `None` when there was
/// nothing to mask (or masking is off) — so the common case costs no clone.
pub fn redact(value: &Value) -> Option<Value> {
    if !enabled() || !has_secret(value) {
        return None;
    }
    let mut copy = value.clone();
    mask(&mut copy);
    Some(copy)
}

/// An account ID as it may be written down.
pub fn account_id(id: u64) -> String {
    if enabled() {
        stand_in(id)
    } else {
        id.to_string()
    }
}

/// The account IDs of this run, numbered as they come.
fn seen() -> MutexGuard<'static, HashMap<u64, usize>> {
    static SEEN: LazyLock<Mutex<HashMap<u64, usize>>> = LazyLock::new(Mutex::default);
    SEEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// What an account ID is called in this run's logs.
fn stand_in(id: u64) -> String {
    let mut seen = seen();
    let next = seen.len() + 1;
    format!("account-{}", *seen.entry(id).or_insert(next))
}

fn is_seen_id(value: &Value) -> bool {
    value.as_u64().is_some_and(|n| n >= SMALLEST_ID && seen().contains_key(&n))
}

/// `text` with every e-mail address in it masked, or `None` when it holds
/// none.
fn mask_emails(text: &str) -> Option<String> {
    let local = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let domain = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    let mut out = String::new();
    let mut done = 0;
    for (at, _) in text.match_indices('@') {
        if at < done {
            continue;
        }
        let before = &text[done..at];
        let start = done + before.trim_end_matches(local).len();
        let after = &text[at + 1..];
        let end = at + 1 + (after.len() - after.trim_start_matches(domain).len());
        let host = text[at + 1..end].trim_matches('.');
        if start == at || !host.contains('.') {
            continue;
        }
        out.push_str(&text[done..start]);
        out.push_str(MASK);
        done = end;
    }
    (done > 0).then(|| out + &text[done..])
}

/// `text` with every account ID in it masked: a number that follows the words
/// `account_id` (in a query, or JSON, percent-encoded or not) or was seen as
/// one. `None` when it holds none.
fn mask_ids(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut done, mut at) = (0, 0);
    while at < bytes.len() {
        if !bytes[at].is_ascii_digit() {
            at += 1;
            continue;
        }
        let end = at + bytes[at..].iter().take_while(|b| b.is_ascii_digit()).count();
        let id = text[at..end].parse().ok().filter(|&id: &u64| {
            id >= SMALLEST_ID && (seen().contains_key(&id) || follows_account_id(&bytes[..at]))
        });
        if let Some(id) = id {
            out.push_str(&text[done..at]);
            out.push_str(&stand_in(id));
            done = end;
        }
        at = end;
    }
    (done > 0).then(|| out + &text[done..])
}

/// Whether `before` ends in `account_id` and what stands between a name and
/// its value: `=`, `":`, `%22%3A`…
fn follows_account_id(before: &[u8]) -> bool {
    let mut rest = before;
    for _ in 0..8 {
        rest = match rest {
            [head @ .., b'%', a, b] if a.is_ascii_hexdigit() && b.is_ascii_hexdigit() => head,
            [head @ .., c] if !c.is_ascii_alphanumeric() && *c != b'_' => head,
            _ => break,
        };
    }
    rest.len() < before.len() && rest.ends_with(b"account_id")
}

/// `text` with the e-mail addresses and account IDs in it masked.
fn mask_text(text: &str) -> Option<String> {
    let mailed = if text.contains('@') { mask_emails(text) } else { None };
    mask_ids(mailed.as_deref().unwrap_or(text)).or(mailed)
}

fn is_secret(key: &str, value: &Value) -> bool {
    SECRET_KEYS.contains(&key) && value.as_str().is_some_and(|s| !s.is_empty())
        || IDENTITY_KEYS.contains(&key) && names_someone(value)
}

fn names_someone(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.as_u64() != Some(0),
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => items.iter().any(names_someone),
        _ => false,
    }
}

fn has_secret(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(k, v)| is_secret(k, v) || has_secret(v)),
        Value::Array(items) => items.iter().any(has_secret),
        Value::String(s) => mask_text(s).is_some(),
        Value::Number(_) => is_seen_id(value),
        _ => false,
    }
}

/// Mask a value that is one: each of a list by itself, so how many there were
/// (and which of them were no one) can still be read.
fn hide(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().filter(|v| names_someone(v)).for_each(hide),
        _ => {
            let masked = value.as_u64().map_or_else(|| MASK.to_string(), stand_in);
            *value = Value::String(masked);
        }
    }
}

fn mask(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                if is_secret(k, v) {
                    hide(v);
                } else {
                    mask(v);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(mask),
        Value::String(s) => {
            if let Some(masked) = mask_text(s) {
                *s = masked;
            }
        }
        Value::Number(_) if is_seen_id(value) => hide(value),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn credential_headers_are_masked_only_while_masking_is_on() {
        assert_eq!(mask_header(true, "Cookie", "sid=abc".into()), MASK);
        assert_eq!(mask_header(true, "authorization", "Bearer x".into()), MASK);
        assert_eq!(mask_header(true, "Set-Cookie", "a=b".into()), MASK);
        assert_eq!(mask_header(true, "content-type", "text/plain".into()), "text/plain");
        assert_eq!(mask_header(true, "cookie", String::new()), "", "nothing to hide");
        assert_eq!(mask_header(false, "cookie", "sid=abc".into()), "sid=abc");
    }

    /// The shapes seen in real logs: the token at the top of `oauth2Check`,
    /// and nested inside a login response.
    #[test]
    fn credentials_are_masked_wherever_they_sit() {
        let check = json!({ "access_token": "968c01fc-39e5", "type": 0 });
        assert_eq!(
            redact(&check),
            Some(json!({ "access_token": MASK, "type": 0 }))
        );
        let nested =
            json!({ "account": { "nickname": "x" }, "list": [{ "connect_token": "abc" }] });
        let masked = redact(&nested).unwrap();
        assert_eq!(masked["list"][0]["connect_token"], MASK);
        assert_eq!(
            masked["account"]["nickname"], "x",
            "everything else is kept"
        );
    }

    /// Who is at the table and who is logged in; a computer player's zero and
    /// how many there are stay readable.
    #[test]
    fn identities_are_masked_wherever_they_sit() {
        let login = json!({
            "account_id": 100000001,
            "account": { "account_id": 100000001, "nickname": "x", "phone": "", "email": "a@b.example" },
        });
        let me = stand_in(100000001);
        assert_eq!(
            redact(&login).unwrap(),
            json!({
                "account_id": me,
                "account": { "account_id": me, "nickname": "x", "phone": "", "email": MASK },
            })
        );
        let table = json!({ "seat_list": [100000001, 0, 0, 100000002], "ready_id_list": [0] });
        assert_eq!(
            redact(&table).unwrap(),
            json!({ "seat_list": [me, 0, 0, stand_in(100000002)], "ready_id_list": [0] })
        );
        assert_ne!(me, stand_in(100000002));
        assert!(me.starts_with("account-") && !me.contains("100000001"));
        assert_eq!(redact(&json!({ "seat_list": [0, 0, 0], "account_id": 0 })), None);
        // Known by now, under whatever name; any other number is left.
        let comment = json!({ "target_id": 100000001, "positions": [100000002, 3], "time": 1700000000 });
        assert_eq!(
            redact(&comment).unwrap(),
            json!({ "target_id": me, "positions": [stand_in(100000002), 3], "time": 1700000000 })
        );
        assert_eq!(redact(&json!({ "account": { "level": { "id": 10101 } } })), None);
    }

    #[test]
    fn an_email_address_is_masked_inside_any_text() {
        assert_eq!(mask_emails("a.b+c@mail.example.com").as_deref(), Some(MASK));
        assert_eq!(
            mask_emails("to x@y.example, z@w.example.").as_deref(),
            Some("to ***, ***"),
        );
        assert_eq!(mask_emails("信箱：x@y.example 完").as_deref(), Some("信箱：*** 完"));
        for text in ["", "@", "a@", "@b.example", "user@host", "5m @ 3p", "a@.."] {
            assert_eq!(mask_emails(text), None, "{text}");
        }
        assert_eq!(redact(&json!({ "extra": ["x@y.example"] })).unwrap(), json!({ "extra": [MASK] }));
    }

    /// The game's own reports carry the ID in their address and body.
    #[test]
    fn an_account_id_is_masked_inside_a_report() {
        let id = stand_in(100000003);
        for (text, masked) in [
            ("?v=1&account_id=100000003&t=1700000000", format!("?v=1&account_id={id}&t=1700000000")),
            ("{\"account_id\":\"100000003\"}", format!("{{\"account_id\":\"{id}\"}}")),
            ("%22account_id%22%3A100000003%7D", format!("%22account_id%22%3A{id}%7D")),
            ("who=100000003", format!("who={id}")),
        ] {
            assert_eq!(mask_text(text), Some(masked), "{text}");
        }
        // Not seen before: only the name says so.
        assert!(mask_text("account_id=100000004").unwrap().starts_with("account_id=account-"));
        for text in ["", "account_id=0", "t=1700000001", "1000000030", "account_id_100000005x"] {
            assert_eq!(mask_text(text), None, "{text}");
        }
    }

    /// Nothing to hide ⇒ no copy; an empty token or a flag that merely
    /// *names* one (`gen_access_token: true`) is not a secret.
    #[test]
    fn frames_without_credentials_pass_untouched() {
        assert_eq!(redact(&json!({ "tile": "5m" })), None);
        assert_eq!(redact(&json!({ "access_token": "" })), None);
        assert_eq!(redact(&json!({ "gen_access_token": true })), None);
    }
}
