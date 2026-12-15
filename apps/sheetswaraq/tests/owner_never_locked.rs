//! The licence lock never shuts the owner out: an owner token keeps the program fully editable at
//! any date, while an ended trial locks it (so the test would notice a gate that stopped asking).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use base64::{Engine, engine::general_purpose::STANDARD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_json::{Value, json};
use waraq_licence::token::{b64url, format_day};
use waraq_licence::ui::{AppName, Gate};
use waraq_licence::{Config, Licence, Mode};

const DAY: i64 = 86_400;
/// 2026-12-15, noon UTC.
const NOW: i64 = 1_797_336_000;

fn key() -> SigningKey {
    SigningKey::from_slice(&[7u8; 32]).unwrap()
}

fn sign(payload: &Value) -> String {
    let body = b64url(payload.to_string().as_bytes());
    let sig: Signature = key().sign(body.as_bytes());
    format!("{body}.{}", b64url(&sig.to_bytes()))
}

/// A licence for the `sheets` program with its own data folder, a throw-away key and a clock.
fn licence(clock: &'static AtomicU64) -> Licence {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("sheetswaraq-licence-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(&dir).unwrap();
    let point = key().verifying_key().to_encoded_point(false);
    let mut cfg = Config::new("sheets", "0.0.0");
    cfg.data_dir = dir;
    cfg.api_base = "https://waraqapps.com".into();
    cfg.public_key = STANDARD.encode(&point.as_bytes()[1..]);
    cfg.test_key = None;
    cfg.bypass = false;
    cfg.clock = Arc::new(move || clock.load(Ordering::SeqCst) as i64);
    Licence::new(cfg)
}

fn token(l: &Licence, plan: Value, owner: bool) -> String {
    sign(&json!({
        "v": 1, "sub": "owner@example.com", "name": "Owner", "deviceId": l.device_id(),
        "products": { "sheets": plan }, "iat": NOW,
        "checkBy": if owner { Value::Null } else { json!(NOW + 30 * DAY) },
    }))
}

#[test]
fn the_owner_can_always_edit_and_save() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let l = licence(&CLOCK);
    let t = token(&l, json!({"plan": "owner", "start": format_day(NOW / DAY), "end": null}), true);
    assert!(l.accept(&t), "the owner token is accepted");
    // Today, years later: never locked.
    for years in [0, 1, 5, 20] {
        CLOCK.store((NOW + years * 365 * DAY) as u64, Ordering::SeqCst);
        let s = l.evaluate();
        assert_eq!(s.mode, Mode::Full, "{years} years on");
        assert!(s.owner);
    }
    let gate = Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق"));
    assert!(gate.can_edit(), "the gate gives the owner full access");
}

#[test]
fn an_ended_plan_locks_a_normal_account() {
    static CLOCK: AtomicU64 = AtomicU64::new(NOW as u64);
    let l = licence(&CLOCK);
    let t = token(&l, json!({"plan": "trial", "start": format_day(NOW / DAY - 40), "end": format_day(NOW / DAY - 10)}), false);
    assert!(l.accept(&t));
    let gate = Gate::with_licence(Arc::new(l), AppName::new("SheetsWaraq", "جداول ورق"));
    assert!(!gate.can_edit(), "an ended trial is read-only");
}
