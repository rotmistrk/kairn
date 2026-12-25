//! The layered scan rules and their resolution for a root.

use super::effective::Effective;
use super::layer::Layer;
use super::pattern::Pattern;
use super::profiles::builtin;
use super::rule::Rule;

/// Rules of the three layers, plus the home directory `~` stands for.
#[derive(Debug, Clone)]
pub struct ScanConfig {
    home: String,
    rules: Vec<(Layer, Rule)>,
}

impl ScanConfig {
    /// A config holding only the built-in profiles.
    pub fn new(home: &str) -> ScanConfig {
        let rules = builtin(home).into_iter().map(|r| (Layer::Builtin, r)).collect();
        ScanConfig {
            home: home.to_string(),
            rules,
        }
    }

    /// The home directory used to expand `~`.
    pub fn home(&self) -> &str {
        &self.home
    }

    /// Adds `rule` to `layer`; it applies after earlier ones.
    pub fn push(&mut self, layer: Layer, rule: Rule) {
        self.rules.push((layer, rule));
    }

    /// Drops the rules of `layer` for `pattern` (all options, or only
    /// `option`). Returns how many were dropped.
    pub fn reset(&mut self, layer: Layer, pattern: &Pattern, option: Option<&str>) -> usize {
        let before = self.rules.len();
        self.rules.retain(|(l, r)| {
            let hit = *l == layer && r.pattern() == pattern;
            !(hit && option.is_none_or(|o| o == r.change().option()))
        });
        before - self.rules.len()
    }

    /// Drops every rule of `layer` (used when a config is reloaded).
    pub fn clear_layer(&mut self, layer: Layer) {
        self.rules.retain(|(l, _)| *l != layer);
    }

    /// The general settings: the rules for `*` alone, every layer (what
    /// the startup note compares a root's settings with).
    pub fn general(&self) -> Effective {
        let mut eff = Effective::default();
        let mut rules: Vec<&(Layer, Rule)> = self.rules.iter().filter(|(_, r)| r.pattern().text() == "*").collect();
        rules.sort_by_key(|(layer, _)| *layer);
        for (layer, rule) in rules {
            if let Err(group) = eff.apply(rule.change(), *layer) {
                log::warn!("unknown scan group {group}");
            }
        }
        eff
    }

    /// Settings for the canonical root `path`. Layers apply in order;
    /// within a layer, a more specific pattern applies after a general one.
    /// A rule naming an unknown group is skipped and reported in the `Err`s.
    pub fn effective(&self, path: &str) -> (Effective, Vec<String>) {
        let mut hits: Vec<(Layer, usize, &Rule)> = Vec::new();
        for (layer, rule) in &self.rules {
            if rule.pattern().matches(path) {
                hits.push((*layer, rule.pattern().literal_len(), rule));
            }
        }
        hits.sort_by_key(|(layer, len, _)| (*layer, *len));
        let mut eff = Effective::default();
        let mut errors = Vec::new();
        for (layer, _, rule) in hits {
            if let Err(group) = eff.apply(rule.change(), layer) {
                errors.push(format!("unknown scan group {group}"));
            }
        }
        (eff, errors)
    }
}
