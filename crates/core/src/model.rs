//! GUI-side model of a kanata configuration.
//!
//! The model is the single source of truth. The frontend sends intents, the
//! backend mutates the [`Project`] and renders it to `.kbd` text. Anything the
//! GUI cannot represent is preserved verbatim through [`Action::Raw`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A kanata key name exactly as it appears in `defsrc` (`"caps"`, `"mbck"`).
pub type KeyName = String;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// Layout ids used by the visual editor, e.g. `["ansi_tkl", "mouse_5btn"]`.
    pub layouts: Vec<String>,
    /// `defcfg` entries rendered in insertion order.
    pub defcfg: Vec<(String, String)>,
    /// `defsrc` order. Every layer is rendered against this order.
    pub src: Vec<KeyName>,
    pub layers: Vec<Layer>,
    pub aliases: BTreeMap<String, Action>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub name: String,
    /// Accent colour used by the GUI only (never rendered to `.kbd`).
    pub color: Option<String>,
    /// Missing entries render as `_` (transparent).
    pub map: BTreeMap<KeyName, Action>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum Mod {
    Ctrl,
    Shift,
    Alt,
    AltGr,
    Meta,
}

impl Mod {
    /// Prefix used in kanata's chord syntax, e.g. `C-S-tab`.
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Ctrl => "C-",
            Self::Shift => "S-",
            Self::Alt => "A-",
            Self::AltGr => "AG-",
            Self::Meta => "M-",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum Action {
    /// Output a key, optionally with modifiers held.
    Key {
        name: KeyName,
        #[serde(default)]
        mods: Vec<Mod>,
    },
    TapHold {
        tap: Box<Action>,
        hold: Box<Action>,
        tap_ms: u16,
        hold_ms: u16,
    },
    LayerWhileHeld {
        layer: String,
    },
    LayerSwitch {
        layer: String,
    },
    OneShot {
        action: Box<Action>,
        timeout_ms: u16,
    },
    Macro {
        steps: Vec<Action>,
    },
    Alias {
        name: String,
    },
    Transparent,
    NoOp,
    /// Escape hatch for anything the GUI cannot model. Rendered verbatim.
    Raw {
        text: String,
    },
}

impl Action {
    #[must_use]
    pub fn key(name: impl Into<String>) -> Self {
        Self::Key {
            name: name.into(),
            mods: Vec::new(),
        }
    }
}

impl Project {
    /// Minimal starter project, used for new configs and in tests.
    #[must_use]
    pub fn starter() -> Self {
        let src: Vec<KeyName> = ["caps", "a", "s", "d", "f", "mbck", "mfwd"]
            .into_iter()
            .map(String::from)
            .collect();

        let mut base = BTreeMap::new();
        base.insert(
            "caps".into(),
            Action::TapHold {
                tap: Box::new(Action::key("esc")),
                hold: Box::new(Action::LayerWhileHeld { layer: "nav".into() }),
                tap_ms: 200,
                hold_ms: 200,
            },
        );
        base.insert("mbck".into(), Action::Alias { name: "back".into() });

        let mut nav = BTreeMap::new();
        nav.insert("s".into(), Action::key("left"));
        nav.insert("d".into(), Action::key("down"));
        nav.insert("f".into(), Action::key("right"));
        nav.insert(
            "mfwd".into(),
            Action::Key {
                name: "tab".into(),
                mods: vec![Mod::Ctrl],
            },
        );

        let mut aliases = BTreeMap::new();
        aliases.insert("back".into(), Action::key("mbck"));

        Self {
            layouts: vec!["ansi_tkl".into(), "mouse_5btn".into()],
            defcfg: vec![("process-unmapped-keys".into(), "yes".into())],
            src,
            layers: vec![
                Layer {
                    name: "base".into(),
                    color: None,
                    map: base,
                },
                Layer {
                    name: "nav".into(),
                    color: Some("#4f8cff".into()),
                    map: nav,
                },
            ],
            aliases,
        }
    }
}
