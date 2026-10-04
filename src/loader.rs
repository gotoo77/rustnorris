use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};

use crate::model::Theme;

const BUILTIN_THEMES: &[(&str, &str)] = &[
    ("anime", include_str!("../themes/anime.toml")),
    ("dev", include_str!("../themes/dev.toml")),
    ("games", include_str!("../themes/games.toml")),
    ("movies", include_str!("../themes/movies.toml")),
    ("music", include_str!("../themes/music.toml")),
];

#[derive(Debug)]
pub struct ThemeCatalog {
    themes: BTreeMap<String, Theme>,
}

impl ThemeCatalog {
    pub fn load(external_dir: Option<&Path>) -> Result<Self> {
        let mut themes = BTreeMap::new();
        for (name, source) in BUILTIN_THEMES {
            let theme = Theme::parse(source)
                .with_context(|| format!("failed to load built-in theme '{name}'"))?;
            themes.insert(theme.name.clone(), theme);
        }

        if let Some(directory) = external_dir {
            ensure!(
                directory.is_dir(),
                "theme directory '{}' does not exist or is not a directory",
                directory.display()
            );
            for path in toml_files(directory)? {
                let source = fs::read_to_string(&path)
                    .with_context(|| format!("failed to read theme file '{}'", path.display()))?;
                let theme = Theme::parse(&source)
                    .with_context(|| format!("failed to parse theme file '{}'", path.display()))?;
                themes.insert(theme.name.clone(), theme);
            }
        }

        Ok(Self { themes })
    }

    pub fn load_default() -> Result<Self> {
        if let Some(directory) = std::env::var_os("RUSTNORRIS_THEMES_DIR") {
            return Self::load(Some(Path::new(&directory)));
        }

        let current_directory_themes = Path::new("themes");
        if current_directory_themes.is_dir() {
            Self::load(Some(current_directory_themes))
        } else {
            Self::load(None)
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.themes.keys().map(String::as_str)
    }

    pub fn get(&self, name: &str) -> Option<&Theme> {
        self.themes.get(name)
    }
}

fn toml_files(directory: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(directory)
        .with_context(|| format!("failed to read theme directory '{}'", directory.display()))?;
    let mut paths = entries
        .map(|entry| entry.map(|item| item.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| {
            format!(
                "failed to inspect theme directory '{}'",
                directory.display()
            )
        })?;
    paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "toml")
    });
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashSet,
        fs,
        path::{Path, PathBuf},
        sync::atomic::{AtomicUsize, Ordering},
    };

    use super::ThemeCatalog;
    use crate::generator::Generator;

    static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rustnorris-loader-test-{}-{id}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("test directory should be created");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn write(&self, name: &str, source: &str) {
            fs::write(self.0.join(name), source).expect("theme fixture should be written");
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("test directory should be removed");
        }
    }

    fn theme_source(name: &str, joke: &str) -> String {
        format!(
            r#"
name = "{name}"
[[recipes]]
template = "{joke}"
"#
        )
    }

    #[test]
    fn lists_builtin_names_in_sorted_order() {
        let catalog = ThemeCatalog::load(None).expect("built-ins should load");

        assert_eq!(
            catalog.names().collect::<Vec<_>>(),
            ["anime", "dev", "games", "movies", "music"]
        );
    }

    #[test]
    fn every_builtin_theme_generates_varied_resolved_jokes() {
        let catalog = ThemeCatalog::load(None).expect("built-ins should load");

        for name in catalog.names() {
            let theme = catalog.get(name).expect("listed theme should exist");
            let mut generator = Generator::seeded(123);
            let jokes = generator
                .generate(theme, 50)
                .expect("built-in theme should generate");

            assert_eq!(jokes.len(), 50, "theme {name}");
            assert!(
                jokes
                    .iter()
                    .all(|joke| !joke.is_empty() && !joke.contains(['{', '}'])),
                "theme {name} left an invalid joke"
            );
            assert!(
                jokes.iter().collect::<HashSet<_>>().len() >= 2,
                "theme {name} did not vary"
            );
        }
    }

    #[test]
    fn adds_external_theme_and_overrides_builtin_by_name() {
        let directory = TestDirectory::new();
        directory.write("extra.toml", &theme_source("extra", "blague externe"));
        directory.write("dev.toml", &theme_source("dev", "dev remplacé"));

        let catalog =
            ThemeCatalog::load(Some(directory.path())).expect("external themes should load");

        assert_eq!(
            catalog.names().collect::<Vec<_>>(),
            ["anime", "dev", "extra", "games", "movies", "music"]
        );
        assert_eq!(
            catalog.get("dev").expect("dev should exist").recipes[0].template,
            "dev remplacé"
        );
    }

    #[test]
    fn rejects_nonexistent_explicit_directory() {
        let path = std::env::temp_dir().join(format!(
            "rustnorris-missing-directory-{}",
            std::process::id()
        ));

        let error = ThemeCatalog::load(Some(&path)).expect_err("missing directory should fail");

        assert!(format!("{error:#}").contains(&path.display().to_string()));
    }

    #[test]
    fn reports_malformed_theme_file_path() {
        let directory = TestDirectory::new();
        directory.write("broken.toml", "not valid = [");

        let error =
            ThemeCatalog::load(Some(directory.path())).expect_err("malformed theme should fail");

        assert!(format!("{error:#}").contains("broken.toml"));
    }

    #[test]
    fn merges_external_files_in_filename_order() {
        let directory = TestDirectory::new();
        directory.write("z-last.toml", &theme_source("dev", "dernier"));
        directory.write("a-first.toml", &theme_source("dev", "premier"));

        let catalog =
            ThemeCatalog::load(Some(directory.path())).expect("external themes should load");

        assert_eq!(
            catalog.get("dev").expect("dev should exist").recipes[0].template,
            "dernier"
        );
    }
}
