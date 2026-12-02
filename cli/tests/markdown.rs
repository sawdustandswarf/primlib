//! Every generated page has its Markdown beside it, up to date: the
//! `.md` and its figures are what `primlib markdown` makes of the `.html`
//! now (GitHub shows the `.md`; GitHub Pages the `.html`).

use std::path::Path;
use std::process::Command;

#[test]
fn markdown_pages_are_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let o = Command::new(env!("CARGO_BIN_EXE_primlib"))
        .args(["markdown", root.to_str().unwrap(), "--check"])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{}\n(regenerate: cargo run --release -p primlib -- markdown)",
        String::from_utf8_lossy(&o.stdout)
    );
}
