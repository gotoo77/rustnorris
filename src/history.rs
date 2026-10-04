use std::collections::VecDeque;

pub(crate) struct History {
    capacity: usize,
    jokes: VecDeque<String>,
    last_recipe: Option<usize>,
}

impl History {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            jokes: VecDeque::with_capacity(capacity),
            last_recipe: None,
        }
    }

    pub(crate) fn contains(&self, joke: &str) -> bool {
        self.jokes.iter().any(|recent| recent == joke)
    }

    pub(crate) fn record(&mut self, joke: String, recipe: usize) {
        if self.capacity > 0 {
            if self.jokes.len() == self.capacity {
                self.jokes.pop_front();
            }
            self.jokes.push_back(joke);
        }
        self.last_recipe = Some(recipe);
    }

    pub(crate) fn last_recipe(&self) -> Option<usize> {
        self.last_recipe
    }

    pub(crate) fn last_joke(&self) -> Option<&str> {
        self.jokes.back().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::History;

    #[test]
    fn history_evicts_old_entries() {
        let mut history = History::new(2);
        history.record("première".to_owned(), 0);
        history.record("deuxième".to_owned(), 1);
        history.record("troisième".to_owned(), 2);

        assert!(!history.contains("première"));
        assert!(history.contains("deuxième"));
        assert!(history.contains("troisième"));
        assert_eq!(history.last_recipe(), Some(2));
    }
}
