use std::collections::HashMap;

use kanata_studio_core::{is_known_key, render, render_action, validate, Action, Mod, Project};

#[test]
fn starter_renders_stably() {
    insta::assert_snapshot!(render(&Project::starter()));
}

#[test]
fn starter_is_accepted_by_kanata_parser() {
    let text = render(&Project::starter());
    validate(&text, HashMap::new()).unwrap_or_else(|p| panic!("{p:#?}\n---\n{text}"));
}

#[test]
fn chord_modifiers_are_sorted_and_deduplicated() {
    let a = Action::Key {
        name: "tab".into(),
        mods: vec![Mod::Shift, Mod::Ctrl, Mod::Shift],
    };
    assert_eq!(render_action(&a), "C-S-tab");
}

#[test]
fn unknown_layer_reports_a_location() {
    let mut p = Project::starter();
    p.layers[0]
        .map
        .insert("a".into(), Action::LayerSwitch { layer: "missing".into() });
    let text = render(&p);
    let problem = validate(&text, HashMap::new()).expect_err("must fail");
    assert!(problem.line.is_some(), "{problem:#?}");
}

#[test]
fn mouse_buttons_are_known_keys() {
    for k in ["mlft", "mrgt", "mmid", "mbck", "mfwd", "mwu", "mwd"] {
        assert!(is_known_key(k), "{k}");
    }
    assert!(!is_known_key("definitely-not-a-key"));
}

#[test]
fn model_roundtrips_through_json() {
    let p = Project::starter();
    let json = serde_json::to_string(&p).unwrap();
    let back: Project = serde_json::from_str(&json).unwrap();
    assert_eq!(p, back);
}
