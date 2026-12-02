//! Data-driven compatibility rules (`compat-rules.toml`): which game class a
//! mod's code extends or references, what feature that is, how well RustMinecraft
//! supports it and the reason shown to the player. The rules are read once per
//! process; bumping `rules_version` invalidates every cached check.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::classes::Feature;

/// How well RustMinecraft supports one feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Works,
    Partly,
    No,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::Works => "works",
            Level::Partly => "partly",
            Level::No => "no",
        }
    }
}

/// One rule: the game class it matches (a full `net/minecraft/...` prefix), an
/// optional simple-name suffix, and the feature it maps to.
#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub class: String,
    #[serde(default)]
    pub suffix: String,
    pub feature: Feature,
    pub level: Level,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub rules_version: u32,
    pub rule: Vec<Rule>,
}

const TOML: &str = include_str!("../compat-rules.toml");

/// The rules, parsed once.
pub fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| toml::from_str(TOML).expect("compat-rules.toml must parse"))
}

/// The version of the rules now compiled in.
pub fn version() -> u32 {
    rules().rules_version
}

/// What a game class (Mojang's names) is, by the rules. The first rule whose
/// `class` prefixes the name (and whose `suffix` ends its simple name) wins.
pub fn kind_of_game_class(name: &str) -> Option<Feature> {
    let simple = name.rsplit('/').next().unwrap_or(name);
    rules()
        .rule
        .iter()
        .find(|r| name.starts_with(&r.class) && (r.suffix.is_empty() || simple.ends_with(&r.suffix)))
        .map(|r| r.feature)
}

/// The level and reason for a feature. Features detected outside the rules
/// (method-based shape, the network interface, brigadier, events, Mixins) fall
/// back to a built-in level and reason.
pub fn info(feature: Feature) -> (Level, String) {
    for r in &rules().rule {
        if r.feature == feature {
            return (r.level, r.reason.clone());
        }
    }
    match feature {
        Feature::BlockShape => (
            Level::Works,
            "block with a shape of its own: it ports with its template's".to_owned(),
        ),
        Feature::Command => (Level::Partly, "command".to_owned()),
        Feature::Network => (Level::Partly, "network message".to_owned()),
        Feature::Events => (Level::Partly, "game event it reacts to".to_owned()),
        Feature::Mixin => (Level::No, "Mixin (a patch to the game's code)".to_owned()),
        // A feature added to the enum but not yet to compat-rules.toml.
        f => (Level::Partly, f.describe(1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_matches_in_order() {
        let v = version();
        assert!(v >= 1);
        assert_eq!(
            kind_of_game_class("net/minecraft/world/level/block/entity/BlockEntity"),
            Some(Feature::BlockEntity)
        );
        assert_eq!(
            kind_of_game_class("net/minecraft/world/level/block/state/BlockBehaviour"),
            Some(Feature::BlockBehaviour)
        );
        assert_eq!(
            kind_of_game_class("net/minecraft/world/inventory/AbstractContainerMenu"),
            Some(Feature::Menu)
        );
        assert_eq!(
            kind_of_game_class("net/minecraft/class_2248"),
            Some(Feature::Unread)
        );
        assert_eq!(
            kind_of_game_class("com/example/SomeModClass"),
            None
        );
    }

    #[test]
    fn every_feature_has_a_level_and_reason() {
        for f in [
            Feature::BlockBehaviour,
            Feature::BlockShape,
            Feature::ItemBehaviour,
            Feature::BlockEntity,
            Feature::Menu,
            Feature::Entity,
            Feature::Screen,
            Feature::Renderer,
            Feature::Worldgen,
            Feature::Recipe,
            Feature::Effect,
            Feature::Enchantment,
            Feature::Particle,
            Feature::Command,
            Feature::Network,
            Feature::Events,
            Feature::Mixin,
            Feature::Unread,
        ] {
            let (level, reason) = info(f);
            assert!(!reason.is_empty(), "{f:?}");
            assert!(matches!(level, Level::Works | Level::Partly | Level::No));
        }
    }
}
