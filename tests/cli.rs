use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

fn command(binary: &str, directory: &TestDirectory) -> Command {
    let mut command = Command::new(binary);
    command
        .env_remove("RUSTNORRIS_THEMES_DIR")
        .current_dir(&directory.0);
    command
}

fn run(binary: &str, args: &[&str]) -> Output {
    let directory = TestDirectory::new();
    command(binary, &directory)
        .args(args)
        .output()
        .expect("binary should run")
}

fn stdout(output: &Output) -> &str {
    std::str::from_utf8(&output.stdout).expect("stdout should be UTF-8")
}

fn stderr(output: &Output) -> &str {
    std::str::from_utf8(&output.stderr).expect("stderr should be UTF-8")
}

fn rustnorris(args: &[&str]) -> Output {
    run(env!("CARGO_BIN_EXE_rustnorris"), args)
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("rustnorris-cli-test-{}-{id}", std::process::id()));
        fs::create_dir(&path).expect("test directory should be created");
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("test directory should be removed");
    }
}

#[test]
fn default_prints_one_minimal_joke() {
    let output = rustnorris(&[]);

    assert!(output.status.success(), "{}", stderr(&output));
    let lines = stdout(&output).lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn positional_theme_and_count_print_requested_jokes() {
    let output = rustnorris(&["dev", "5"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 5);
}

#[test]
fn theme_flag_selects_theme() {
    let output = rustnorris(&["--theme", "dev"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 1);
}

#[test]
fn long_theme_and_count_flags_print_requested_jokes() {
    let output = rustnorris(&["--theme", "dev", "--count", "5"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 5);
}

#[test]
fn short_theme_and_count_flags_print_requested_jokes() {
    let output = rustnorris(&["-t", "dev", "-n", "5"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 5);
}

#[test]
fn count_flag_without_theme_uses_a_random_theme() {
    let output = rustnorris(&["--count", "5"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 5);
}

#[test]
fn fixed_seed_is_reproducible() {
    let first = rustnorris(&["--seed", "42", "dev", "12"]);
    let second = rustnorris(&["--seed", "42", "dev", "12"]);

    assert!(first.status.success(), "{}", stderr(&first));
    assert!(second.status.success(), "{}", stderr(&second));
    assert_eq!(first.stdout, second.stdout);
}

#[test]
fn lists_themes_without_decoration() {
    let output = rustnorris(&["--list-themes"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "anime\ndev\ngames\nmovies\nmusic\n");
}

#[test]
fn cli_tests_ignore_inherited_theme_sources() {
    let directory = TestDirectory::new();
    let themes = directory.0.join("themes");
    fs::create_dir(&themes).expect("themes directory should be created");
    fs::write(
        themes.join("copains.toml"),
        r#"
name = "copains"
[[recipes]]
template = "Chuck Norris retrouve ses copains."
"#,
    )
    .expect("fixture should be written");

    // Re-run the other CLI tests in a polluted parent process, without changing
    // the environment or working directory shared by parallel tests.
    for configured_directory in [true, false] {
        let mut command = Command::new(std::env::current_exe().expect("test binary should exist"));
        command
            .args([
                "--skip",
                "cli_tests_ignore_inherited_theme_sources",
                "--nocapture",
            ])
            .current_dir(&directory.0);
        if configured_directory {
            command.env("RUSTNORRIS_THEMES_DIR", &themes);
        } else {
            command.env_remove("RUSTNORRIS_THEMES_DIR");
        }
        let output = command.output().expect("CLI tests should run");

        assert!(
            output.status.success(),
            "configured_directory={configured_directory}:\n{}\n{}",
            stdout(&output),
            stderr(&output)
        );
    }
}

#[test]
fn every_builtin_theme_is_available_positionally() {
    for theme in ["anime", "dev", "games", "movies", "music"] {
        let output = rustnorris(&["--seed", "17", theme]);
        assert!(output.status.success(), "{theme}: {}", stderr(&output));
        assert_eq!(stdout(&output).lines().count(), 1, "theme {theme}");
    }
}

#[test]
fn rejects_unknown_theme() {
    let output = rustnorris(&["unknown"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("unknown theme 'unknown'"));
}

#[test]
fn rejects_conflicting_theme_forms() {
    let output = rustnorris(&["--theme", "dev", "games"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cannot be used with"));
}

#[test]
fn rejects_conflicting_count_forms() {
    let output = rustnorris(&["dev", "5", "--count", "3"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cannot be used with"));
}

#[test]
fn rejects_repeated_count_flag() {
    let output = rustnorris(&["--count", "5", "--count", "3"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cannot be used multiple times"));
}

#[test]
fn rejects_counts_outside_one_to_one_hundred() {
    for args in [
        ["dev", "0", ""],
        ["dev", "101", ""],
        ["--count", "0", ""],
        ["-n", "101", ""],
    ] {
        let args = args
            .into_iter()
            .filter(|arg| !arg.is_empty())
            .collect::<Vec<_>>();
        let output = rustnorris(&args);
        assert!(!output.status.success(), "{args:?} was accepted");
        assert!(stderr(&output).contains("1..=100"), "{}", stderr(&output));
    }
}

#[test]
fn games_theme_uses_grammaticalized_speedrun_levels() {
    let output = rustnorris(&["--seed", "42", "games", "100"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("d'un donjon infini"));
    assert!(!stdout(&output).contains("de un donjon infini"));
}

#[test]
fn dev_theme_uses_a_complete_force_push_request() {
    let output = rustnorris(&["--seed", "42", "dev", "100"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("demande à Chuck Norris d'attendre avant de faire un force push")
    );
    assert!(!stdout(&output).contains("demande à Chuck Norris avant de faire un force push"));
}

#[test]
fn preserves_utf8_on_stdout() {
    let directory = TestDirectory::new();
    fs::write(
        directory.0.join("accent.toml"),
        r#"
name = "accent"
[[recipes]]
template = "Chuck Norris débogue même les caractères accentués."
"#,
    )
    .expect("fixture should be written");

    let output = command(env!("CARGO_BIN_EXE_rustnorris"), &directory)
        .args(["accent"])
        .env("RUSTNORRIS_THEMES_DIR", &directory.0)
        .output()
        .expect("binary should run");

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Chuck Norris débogue même les caractères accentués.\n"
    );
}

#[test]
fn reports_malformed_configured_theme() {
    let directory = TestDirectory::new();
    fs::write(directory.0.join("broken.toml"), "not valid = [").expect("fixture should be written");

    let output = command(env!("CARGO_BIN_EXE_rustnorris"), &directory)
        .env("RUSTNORRIS_THEMES_DIR", &directory.0)
        .output()
        .expect("binary should run");

    assert!(!output.status.success());
    assert!(stderr(&output).contains("broken.toml"));
}

#[test]
fn cnj_alias_uses_the_same_cli() {
    let output = run(env!("CARGO_BIN_EXE_cnj"), &["--seed", "9", "dev"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 1);
}
