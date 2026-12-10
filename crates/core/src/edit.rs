//! Edits the frontend can request. All mutations of a [`Project`] go through
//! [`apply`], which keeps `defsrc` and layer references consistent.

use serde::{Deserialize, Serialize};

use crate::model::{Action, KeyName, Layer, Project};
use crate::validate::is_known_key;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Intent {
    /// Set or clear (`action: None` means transparent) a key on a layer.
    /// The key is appended to `defsrc` if it is not there yet.
    SetAction {
        layer: String,
        key: KeyName,
        action: Option<Action>,
    },
    AddLayer {
        name: String,
        color: Option<String>,
    },
    RemoveLayer {
        name: String,
    },
    RenameLayer {
        from: String,
        to: String,
    },
    SetLayerColor {
        name: String,
        color: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", content = "detail", rename_all = "kebab-case")]
pub enum EditError {
    #[error("unknown layer `{0}`")]
    UnknownLayer(String),
    #[error("layer `{0}` already exists")]
    DuplicateLayer(String),
    #[error("`{0}` is not a valid layer name")]
    InvalidLayerName(String),
    #[error("`{0}` is not a key kanata knows")]
    UnknownKey(String),
    #[error("the first layer cannot be removed")]
    CannotRemoveBase,
}

fn valid_layer_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

fn layer_mut<'a>(p: &'a mut Project, name: &str) -> Result<&'a mut Layer, EditError> {
    p.layers
        .iter_mut()
        .find(|l| l.name == name)
        .ok_or_else(|| EditError::UnknownLayer(name.to_owned()))
}

/// Rewrite layer references inside an action tree.
fn rename_refs(action: &mut Action, from: &str, to: &str) {
    match action {
        Action::LayerWhileHeld { layer } | Action::LayerSwitch { layer } if layer == from => {
            to.clone_into(layer);
        }
        Action::TapHold { tap, hold, .. } => {
            rename_refs(tap, from, to);
            rename_refs(hold, from, to);
        }
        Action::OneShot { action, .. } => rename_refs(action, from, to),
        Action::Macro { steps } => steps.iter_mut().for_each(|s| rename_refs(s, from, to)),
        _ => {}
    }
}

/// Replace references to a removed layer with no-ops, at any depth.
fn clear_refs(action: &mut Action, name: &str) {
    match action {
        Action::LayerWhileHeld { layer } | Action::LayerSwitch { layer } if layer == name => {
            *action = Action::NoOp;
        }
        Action::TapHold { tap, hold, .. } => {
            clear_refs(tap, name);
            clear_refs(hold, name);
        }
        Action::OneShot { action, .. } => clear_refs(action, name),
        Action::Macro { steps } => steps.iter_mut().for_each(|s| clear_refs(s, name)),
        _ => {}
    }
}

fn for_each_action(p: &mut Project, mut f: impl FnMut(&mut Action)) {
    p.layers
        .iter_mut()
        .flat_map(|l| l.map.values_mut())
        .chain(p.aliases.values_mut())
        .for_each(&mut f);
}

/// Apply one intent.
///
/// # Errors
/// Returns an [`EditError`] and leaves the project unchanged when the intent
/// is invalid.
pub fn apply(p: &mut Project, intent: Intent) -> Result<(), EditError> {
    match intent {
        Intent::SetAction { layer, key, action } => {
            if !is_known_key(&key) {
                return Err(EditError::UnknownKey(key));
            }
            let in_src = p.src.contains(&key);
            let l = layer_mut(p, &layer)?;
            match action {
                None | Some(Action::Transparent) => {
                    l.map.remove(&key);
                }
                Some(a) => {
                    l.map.insert(key.clone(), a);
                    if !in_src {
                        p.src.push(key);
                    }
                }
            }
        }
        Intent::AddLayer { name, color } => {
            if !valid_layer_name(&name) {
                return Err(EditError::InvalidLayerName(name));
            }
            if p.layers.iter().any(|l| l.name == name) {
                return Err(EditError::DuplicateLayer(name));
            }
            p.layers.push(Layer {
                name,
                color,
                map: std::collections::BTreeMap::new(),
            });
        }
        Intent::RemoveLayer { name } => {
            let idx = p
                .layers
                .iter()
                .position(|l| l.name == name)
                .ok_or_else(|| EditError::UnknownLayer(name.clone()))?;
            if idx == 0 {
                return Err(EditError::CannotRemoveBase);
            }
            p.layers.remove(idx);
            // Dangling references would make kanata reject the config.
            for_each_action(p, |a| clear_refs(a, &name));
        }
        Intent::RenameLayer { from, to } => {
            if !valid_layer_name(&to) {
                return Err(EditError::InvalidLayerName(to));
            }
            if p.layers.iter().any(|l| l.name == to) {
                return Err(EditError::DuplicateLayer(to));
            }
            to.clone_into(&mut layer_mut(p, &from)?.name);
            for_each_action(p, |a| rename_refs(a, &from, &to));
        }
        Intent::SetLayerColor { name, color } => layer_mut(p, &name)?.color = color,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_a_new_key_extends_defsrc() {
        let mut p = Project::starter();
        apply(
            &mut p,
            Intent::SetAction {
                layer: "base".into(),
                key: "mmid".into(),
                action: Some(Action::key("ret")),
            },
        )
        .unwrap();
        assert_eq!(p.src.last().map(String::as_str), Some("mmid"));
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let mut p = Project::starter();
        let err = apply(
            &mut p,
            Intent::SetAction {
                layer: "base".into(),
                key: "nope".into(),
                action: None,
            },
        )
        .unwrap_err();
        assert_eq!(err, EditError::UnknownKey("nope".into()));
    }

    #[test]
    fn rename_updates_nested_references() {
        let mut p = Project::starter();
        apply(
            &mut p,
            Intent::RenameLayer {
                from: "nav".into(),
                to: "arrows".into(),
            },
        )
        .unwrap();
        let rendered = crate::render(&p);
        assert!(rendered.contains("(layer-while-held arrows)"), "{rendered}");
        assert!(!rendered.contains(" nav"), "{rendered}");
    }

    #[test]
    fn removing_a_layer_clears_references_and_stays_valid() {
        let mut p = Project::starter();
        apply(&mut p, Intent::RemoveLayer { name: "nav".into() }).unwrap();
        let text = crate::render(&p);
        crate::validate(&text, std::collections::HashMap::new()).unwrap();
    }

    #[test]
    fn base_layer_cannot_be_removed() {
        let mut p = Project::starter();
        assert_eq!(
            apply(&mut p, Intent::RemoveLayer { name: "base".into() }),
            Err(EditError::CannotRemoveBase)
        );
    }
}
