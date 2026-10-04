use anyhow::{Result, bail, ensure};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    history::History,
    model::{Recipe, Theme},
};

const HISTORY_CAPACITY: usize = 32;
const MAX_RANDOM_ATTEMPTS: usize = 32;

pub struct Generator {
    rng: StdRng,
    history: History,
}

impl Generator {
    pub fn seeded(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
            history: History::new(HISTORY_CAPACITY),
        }
    }

    pub fn from_entropy() -> Self {
        Self {
            rng: StdRng::from_os_rng(),
            history: History::new(HISTORY_CAPACITY),
        }
    }

    pub fn choose_index(&mut self, upper: usize) -> Result<usize> {
        ensure!(upper > 0, "cannot choose from an empty collection");
        Ok(self.rng.random_range(0..upper))
    }

    pub fn generate(&mut self, theme: &Theme, count: usize) -> Result<Vec<String>> {
        ensure!(
            !theme.recipes.is_empty(),
            "theme '{}' contains no recipes",
            theme.name
        );

        let mut jokes = Vec::with_capacity(count);
        for _ in 0..count {
            let mut first_candidate = None;
            let mut accepted = None;

            for _ in 0..MAX_RANDOM_ATTEMPTS {
                let recipe_index = self.choose_recipe(theme.recipes.len())?;
                let candidate = self.render(&theme.recipes[recipe_index])?;
                if first_candidate.is_none() {
                    first_candidate = Some((candidate.clone(), recipe_index));
                }
                if !self.history.contains(&candidate) {
                    accepted = Some((candidate, recipe_index));
                    break;
                }
            }

            let (joke, recipe_index) = accepted
                .or_else(|| self.find_non_immediate_alternative(theme))
                .or(first_candidate)
                .ok_or_else(|| anyhow::anyhow!("theme '{}' generated no joke", theme.name))?;
            self.history.record(joke.clone(), recipe_index);
            jokes.push(joke);
        }
        Ok(jokes)
    }

    fn choose_recipe(&mut self, recipe_count: usize) -> Result<usize> {
        if recipe_count == 1 {
            return Ok(0);
        }
        let Some(previous) = self.history.last_recipe() else {
            return self.choose_index(recipe_count);
        };
        let choice = self.choose_index(recipe_count - 1)?;
        Ok(if choice >= previous {
            choice + 1
        } else {
            choice
        })
    }

    fn render(&mut self, recipe: &Recipe) -> Result<String> {
        let mut joke = recipe.template.clone();
        for (name, values) in &recipe.slots {
            let index = self.choose_index(values.len())?;
            joke = joke.replace(&format!("{{{name}}}"), &values[index]);
        }
        ensure_resolved(joke)
    }

    fn find_non_immediate_alternative(&self, theme: &Theme) -> Option<(String, usize)> {
        let previous = self.history.last_joke()?;
        let previous_recipe = self.history.last_recipe();
        let other_recipes =
            (0..theme.recipes.len()).filter(|index| Some(*index) != previous_recipe);
        let last_recipe = (0..theme.recipes.len()).filter(|index| Some(*index) == previous_recipe);

        for recipe_index in other_recipes.chain(last_recipe) {
            if let Some(candidate) = alternative_from_recipe(&theme.recipes[recipe_index], previous)
            {
                return Some((candidate, recipe_index));
            }
        }
        None
    }
}

fn alternative_from_recipe(recipe: &Recipe, previous: &str) -> Option<String> {
    let baseline = render_first_values(recipe);
    if baseline != previous && !contains_brace(&baseline) {
        return Some(baseline);
    }
    for (changed_name, values) in &recipe.slots {
        for value in values.iter().skip(1) {
            let mut candidate = recipe.template.clone();
            for (name, candidates) in &recipe.slots {
                let selected = if name == changed_name {
                    value
                } else {
                    candidates.first()?
                };
                candidate = candidate.replace(&format!("{{{name}}}"), selected);
            }
            if candidate != previous && !contains_brace(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn render_first_values(recipe: &Recipe) -> String {
    recipe
        .slots
        .iter()
        .fold(recipe.template.clone(), |rendered, (name, values)| {
            values.first().map_or(rendered.clone(), |value| {
                rendered.replace(&format!("{{{name}}}"), value)
            })
        })
}

fn ensure_resolved(joke: String) -> Result<String> {
    if contains_brace(&joke) {
        bail!("generated joke contains an unresolved placeholder");
    }
    Ok(joke)
}

fn contains_brace(value: &str) -> bool {
    value.contains(['{', '}'])
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::Generator;
    use crate::model::Theme;

    fn variable_theme() -> Theme {
        Theme::parse(
            r#"
name = "test"
[[recipes]]
template = "Chuck Norris {action}."
[recipes.slots]
action = ["compile", "débogue", "déploie"]
[[recipes]]
template = "Le kernel {reaction}."
[recipes.slots]
reaction = ["s'excuse", "redémarre", "attend"]
"#,
        )
        .expect("test theme should be valid")
    }

    #[test]
    fn same_seed_produces_same_sequence() {
        let theme = variable_theme();
        let mut first = Generator::seeded(42);
        let mut second = Generator::seeded(42);

        assert_eq!(
            first.generate(&theme, 20).expect("generation should work"),
            second.generate(&theme, 20).expect("generation should work")
        );
    }

    #[test]
    fn different_recipes_do_not_repeat_immediately() {
        let theme = Theme::parse(
            r#"
name = "test"
[[recipes]]
template = "recette A"
[[recipes]]
template = "recette B"
[[recipes]]
template = "recette C"
"#,
        )
        .expect("test theme should be valid");
        let mut generator = Generator::seeded(7);

        let jokes = generator
            .generate(&theme, 30)
            .expect("generation should work");

        assert!(jokes.windows(2).all(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn jokes_do_not_repeat_immediately_when_an_alternative_exists() {
        let theme = Theme::parse(
            r#"
name = "test"
[[recipes]]
template = "Chuck Norris {action}."
[recipes.slots]
action = ["compile", "débogue"]
"#,
        )
        .expect("test theme should be valid");
        let mut generator = Generator::seeded(3);

        let jokes = generator
            .generate(&theme, 20)
            .expect("generation should work");

        assert!(jokes.windows(2).all(|pair| pair[0] != pair[1]));
        assert_eq!(jokes.iter().collect::<HashSet<_>>().len(), 2);
    }

    #[test]
    fn leaves_no_placeholder() {
        let theme = variable_theme();
        let mut generator = Generator::seeded(11);

        let jokes = generator
            .generate(&theme, 50)
            .expect("generation should work");

        assert!(
            jokes
                .iter()
                .all(|joke| !joke.contains('{') && !joke.contains('}'))
        );
    }

    #[test]
    fn fallback_prefers_a_different_recipe() {
        let theme = Theme::parse(
            r#"
name = "test"
[[recipes]]
template = "A {value}"
[recipes.slots]
value = ["un", "deux"]
[[recipes]]
template = "B"
"#,
        )
        .expect("test theme should be valid");
        let mut generator = Generator::seeded(1);
        generator.history.record("A un".to_owned(), 0);

        let alternative = generator
            .find_non_immediate_alternative(&theme)
            .expect("another recipe should be available");

        assert_eq!(alternative.1, 1);
    }
}
