//! Every key name used by the frontend layouts must be a key kanata knows.

use std::path::PathBuf;

use kanata_studio_core::is_known_key;

fn collect_legends(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::Array(items) => items.iter().for_each(|i| collect_legends(i, out)),
        serde_json::Value::String(s) => out.push(s.clone()),
        _ => {} // KLE property objects
    }
}

const PLATFORM_SPECIFIC: &[&str] = &["prnt"];

#[test]
fn layout_legends_are_kanata_key_names() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../src/lib/layouts");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("layouts dir") {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut legends = Vec::new();
        collect_legends(&json["kle"], &mut legends);
        for k in legends {
            // Keys that do not exist on every OS (Macs have no Print Screen).
            if PLATFORM_SPECIFIC.contains(&k.as_str()) && !is_known_key(&k) {
                continue;
            }
            assert!(is_known_key(&k), "{}: `{k}`", path.display());
            checked += 1;
        }
    }
    assert!(checked > 0, "no layouts found in {}", dir.display());
}
