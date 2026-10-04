use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Theme {
    pub name: String,
    pub recipes: Vec<Recipe>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Recipe {
    pub template: String,
    #[serde(default)]
    pub slots: BTreeMap<String, Vec<String>>,
}

impl Theme {
    pub fn parse(source: &str) -> Result<Self> {
        let theme: Self = toml::from_str(source).context("invalid theme TOML")?;
        theme.validate()?;
        Ok(theme)
    }

    fn validate(&self) -> Result<()> {
        ensure!(!self.name.trim().is_empty(), "theme name must not be empty");
        ensure!(
            !self.recipes.is_empty(),
            "theme '{}' must contain at least one recipe",
            self.name
        );

        for (index, recipe) in self.recipes.iter().enumerate() {
            recipe
                .validate()
                .with_context(|| format!("invalid recipe {index} in theme '{}'", self.name))?;
        }
        Ok(())
    }
}

impl Recipe {
    pub fn placeholders(&self) -> Result<BTreeSet<String>> {
        ensure!(
            !self.template.trim().is_empty(),
            "template must not be empty"
        );

        let mut placeholders = BTreeSet::new();
        let mut remaining = self.template.as_str();
        while let Some(position) = remaining.find(['{', '}']) {
            let marker = remaining.as_bytes()[position];
            if marker == b'}' {
                bail!("template contains an unmatched closing brace");
            }

            let after_open = &remaining[position + 1..];
            let Some(close) = after_open.find('}') else {
                bail!("template contains an unmatched opening brace");
            };
            let name = &after_open[..close];
            ensure!(
                !name.is_empty()
                    && name
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric() || character == '_'),
                "template contains invalid placeholder '{{{name}}}'"
            );
            placeholders.insert(name.to_owned());
            remaining = &after_open[close + 1..];
        }
        Ok(placeholders)
    }

    fn validate(&self) -> Result<()> {
        let placeholders = self.placeholders()?;
        let slot_names = self.slots.keys().cloned().collect::<BTreeSet<_>>();

        if let Some(missing) = placeholders.difference(&slot_names).next() {
            bail!("template placeholder '{missing}' has no slot");
        }
        if let Some(extra) = slot_names.difference(&placeholders).next() {
            bail!("slot '{extra}' is not used by the template");
        }
        for (name, values) in &self.slots {
            ensure!(!values.is_empty(), "slot '{name}' must not be empty");
            ensure!(
                values
                    .iter()
                    .all(|value| { !value.trim().is_empty() && !value.contains(['{', '}']) }),
                "slot '{name}' contains an empty value or brace"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Recipe, Theme};

    const VALID_THEME: &str = r#"
name = "dev"

[[recipes]]
template = "Quand Chuck Norris {action} {target}, {reaction}."

[recipes.slots]
action = ["débogue"]
target = ["un kernel"]
reaction = ["le compilateur s'excuse"]
"#;

    #[test]
    fn parses_valid_recipe_local_slots() {
        let theme = Theme::parse(VALID_THEME).expect("valid theme should parse");

        assert_eq!(theme.name, "dev");
        assert_eq!(theme.recipes.len(), 1);
        let recipe = &theme.recipes[0];
        assert_eq!(
            recipe.template,
            "Quand Chuck Norris {action} {target}, {reaction}."
        );
        assert_eq!(recipe.slots["action"], ["débogue"]);
        assert_eq!(recipe.slots["target"], ["un kernel"]);
        assert_eq!(recipe.slots["reaction"], ["le compilateur s'excuse"]);
    }

    #[test]
    fn preserves_utf8_values() {
        let theme = Theme::parse(VALID_THEME).expect("valid theme should parse");

        assert_eq!(theme.recipes[0].slots["action"], ["débogue"]);
        assert_eq!(
            theme.recipes[0].slots["reaction"],
            ["le compilateur s'excuse"]
        );
    }

    #[test]
    fn rejects_missing_extra_and_empty_slots() {
        let invalid_themes = [
            (
                "missing target slot",
                r#"
name = "dev"
[[recipes]]
template = "Chuck Norris compile {target}."
"#,
                "target",
            ),
            (
                "extra action slot",
                r#"
name = "dev"
[[recipes]]
template = "Chuck Norris compile."
[recipes.slots]
action = ["vite"]
"#,
                "action",
            ),
            (
                "empty action slot",
                r#"
name = "dev"
[[recipes]]
template = "Chuck Norris {action}."
[recipes.slots]
action = []
"#,
                "action",
            ),
            (
                "blank action value",
                r#"
name = "dev"
[[recipes]]
template = "Chuck Norris {action}."
[recipes.slots]
action = ["  "]
"#,
                "action",
            ),
            (
                "brace in action value",
                r#"
name = "dev"
[[recipes]]
template = "Chuck Norris {action}."
[recipes.slots]
action = ["compile {vite}"]
"#,
                "action",
            ),
        ];

        for (case, source, expected) in invalid_themes {
            let error = Theme::parse(source).expect_err(case);
            assert!(format!("{error:#}").contains(expected), "{case}: {error:#}");
        }
    }

    #[test]
    fn rejects_malformed_braces() {
        let invalid_templates = [
            "Chuck Norris {action.",
            "Chuck Norris action}.",
            "Chuck Norris {}.",
            "Chuck Norris {{action}}.",
            "Chuck Norris {bad-name}.",
        ];

        for template in invalid_templates {
            let recipe = Recipe {
                template: template.to_owned(),
                slots: Default::default(),
            };
            let error = recipe.placeholders().expect_err(template);
            assert!(format!("{error:#}").contains("template"));
        }
    }

    #[test]
    fn embedded_dev_theme_is_valid() {
        let source = include_str!("../themes/dev.toml");
        let theme = Theme::parse(source).expect("embedded dev theme should be valid");

        assert_eq!(theme.name, "dev");
        assert!(theme.recipes.len() >= 10);
        assert!(source.contains("borrow checker"));
        assert!(source.contains("Git"));
        assert!(source.contains("WSL"));
        assert!(source.contains("kernel"));
    }

    #[test]
    fn anime_training_recipe_keeps_scene_parts_compatible() {
        let theme = Theme::parse(include_str!("../themes/anime.toml"))
            .expect("embedded anime theme should be valid");
        let recipe = theme
            .recipes
            .iter()
            .find(|recipe| recipe.template.contains("s'entraîne"))
            .expect("anime should have a training recipe");

        assert_eq!(
            recipe
                .placeholders()
                .expect("training template should be valid")
                .into_iter()
                .collect::<Vec<_>>(),
            ["training_scene"]
        );
    }
}
