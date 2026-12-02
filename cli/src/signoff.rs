//! Sign-off of the primitives' pages, as `tools/signoff.py` keeps it: each
//! page's document and drawing fingerprinted as it is written, and their
//! state read from the ledger (`signoff.json`). This reads the ledger only;
//! signing off is `tools/signoff.py`'s, and the user's.
//!
//! A fingerprint is the first 16 hex digits of the SHA-256 of what was
//! signed. The Rust pages' bytes are their own, not the Python's, so a page
//! signed off as the Python wrote it shows here as changed since.

use std::path::{Path, PathBuf};

use primlib_prim::json::{self, Value};

/// The ledger: `PRIMLIB_SIGNOFF`, else the repository's `signoff.json`.
fn ledger_path() -> PathBuf {
    match std::env::var_os("PRIMLIB_SIGNOFF") {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("../signoff.json"),
    }
}

/// The ledger's records, or none if there's no ledger.
pub fn load() -> Value {
    std::fs::read_to_string(ledger_path()).ok().and_then(|t| json::parse(&t).ok()).unwrap_or(Value::Null)
}

/// One sign-off: what was signed, by whom, when, at which version.
#[derive(Clone)]
pub struct Record {
    pub version: String,
    pub by: String,
    pub date: String,
    pub fingerprint: String,
    /// What it covered, if not the whole item.
    pub note: String,
    /// Every sign-off of what this one signed (the same fingerprint), in
    /// order, one per signer and note (empty but for `latest`'s).
    pub signers: Vec<Record>,
}

/// The last sign-off of a page's item; its `signers`, every sign-off of
/// what it signed (the same fingerprint), in order, one per signer and note
/// (`tools/signoff.py`'s `latest`).
fn latest(ledger: &Value, key: &str, item: &str) -> Option<Record> {
    let field = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let record = |r: &Value| Record {
        version: field(r, "version"),
        by: field(r, "by"),
        date: field(r, "date"),
        fingerprint: field(r, "fingerprint"),
        note: field(r, "note"),
        signers: vec![],
    };
    let recs: Vec<Record> =
        ledger.get(key)?.as_array()?.iter().filter(|r| field(r, "item") == item).map(record).collect();
    let last = recs.last()?;
    let mut signers: Vec<Record> = vec![];
    for r in &recs {
        if r.fingerprint == last.fingerprint && !signers.iter().any(|s| (&s.by, &s.note) == (&r.by, &r.note)) {
            signers.push(r.clone());
        }
    }
    Some(Record { signers, ..last.clone() })
}

/// An item's state: signed, changed since it was signed, not signed, or
/// (`None`) an item the page hasn't got.
pub enum State {
    Signed(Record),
    Changed(Record),
    Unsigned,
}

pub fn state(ledger: &Value, key: &str, item: &str, current: Option<&str>) -> Option<State> {
    let current = current?;
    if current.is_empty() {
        return Some(State::Unsigned);
    }
    Some(match latest(ledger, key, item) {
        None => State::Unsigned,
        Some(r) if r.fingerprint == current => State::Signed(r),
        Some(r) => State::Changed(r),
    })
}

/// `v0.1 RB 2026-11-25`: the version (if recorded), initials, what it
/// covered (if not all) and date; a line for each of its `signers`.
pub fn signed_as(r: &Record) -> String {
    let one = |r: &Record| {
        let v = if r.version.is_empty() { String::new() } else { format!("v{} ", r.version) };
        let note = if r.note.is_empty() { String::new() } else { format!(" ({})", r.note) };
        format!("{v}{}{note} {}", r.by, r.date)
    };
    if r.signers.is_empty() { one(r) } else { r.signers.iter().map(one).collect::<Vec<_>>().join("\n") }
}

/// What a page in development shows instead of its state.
pub const DEVELOPMENT: &str = "in development: not ready for sign-off";

/// As the page and the index show a state (for a page in development,
/// that it isn't ready).
pub fn label(s: Option<&State>, development: bool) -> String {
    match s {
        None => "—".into(),
        Some(_) if development => DEVELOPMENT.into(),
        Some(State::Unsigned) => "not signed off".into(),
        Some(State::Signed(r)) => signed_as(r),
        Some(State::Changed(r)) => format!("changed since {}", signed_as(r)),
    }
}

/// The comment a page carries its fingerprints in (and, for a page in
/// development, `status=development`).
pub fn mark(document: &str, drawing: Option<&str>, development: bool) -> String {
    let mut out = format!("<!-- primlib-fingerprints document={document}");
    if let Some(d) = drawing {
        out.push_str(&format!(" drawing={d}"));
    }
    if development {
        out.push_str(" status=development");
    }
    out.push_str(" -->");
    out
}

/// The fingerprints in a page as written: (document, drawing). A page
/// written before there were any has an empty document's (not signed off).
pub fn page_fingerprints(page: &Path) -> (Option<String>, Option<String>) {
    let Ok(text) = std::fs::read_to_string(page) else { return (None, None) };
    let Some(i) = text.find("<!-- primlib-fingerprints ") else { return (Some(String::new()), Some(String::new())) };
    let rest = &text[i + "<!-- primlib-fingerprints ".len()..];
    let fields = &rest[..rest.find(" -->").unwrap_or(rest.len())];
    let get = |k: &str| fields.split(' ').find_map(|kv| kv.strip_prefix(&format!("{k}="))).map(String::from);
    (get("document"), get("drawing"))
}

/// The first 16 hex digits of `text`'s SHA-256.
pub fn fingerprint(text: &str) -> String {
    sha256(text.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 (FIPS 180-4).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_are_the_pythons() {
        // hashlib.sha256(b"").hexdigest()[:16], and of "abc".
        assert_eq!(fingerprint(""), "e3b0c44298fc1c14");
        assert_eq!(fingerprint("abc"), "ba7816bf8f01cfea");
        // Over one block.
        assert_eq!(fingerprint("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8");
    }
}
