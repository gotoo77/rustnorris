use std::io::{self, BufWriter, Write};

use anyhow::{Result, bail};
use clap::Parser;

use crate::{generator::Generator, loader::ThemeCatalog};

#[derive(Debug, Parser)]
#[command(
    name = "rustnorris",
    version,
    about = "Blagues Chuck Norris procédurales"
)]
pub struct Cli {
    #[arg(long)]
    list_themes: bool,

    #[arg(long)]
    seed: Option<u64>,

    #[arg(
        short = 't',
        long = "theme",
        value_name = "THEME",
        conflicts_with = "theme"
    )]
    theme_option: Option<String>,

    #[arg(value_name = "THEME")]
    theme: Option<String>,

    #[arg(value_name = "COUNT", value_parser = parse_count)]
    count: Option<usize>,

    #[arg(
        short = 'n',
        long = "count",
        value_name = "COUNT",
        value_parser = parse_count,
        conflicts_with = "count"
    )]
    count_option: Option<usize>,
}

fn parse_count(value: &str) -> Result<usize, String> {
    let count = value
        .parse::<usize>()
        .map_err(|_| "COUNT must be an integer in 1..=100".to_owned())?;
    if (1..=100).contains(&count) {
        Ok(count)
    } else {
        Err("COUNT must be in 1..=100".to_owned())
    }
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let catalog = ThemeCatalog::load_default()?;
    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    if cli.list_themes {
        for name in catalog.names() {
            writeln!(output, "{name}")?;
        }
        return Ok(());
    }

    let mut generator = cli
        .seed
        .map_or_else(Generator::from_entropy, Generator::seeded);
    let requested_theme = cli.theme_option.or(cli.theme);
    let theme_name = if let Some(name) = requested_theme {
        name
    } else {
        let names = catalog.names().collect::<Vec<_>>();
        let index = generator.choose_index(names.len())?;
        names[index].to_owned()
    };
    let Some(theme) = catalog.get(&theme_name) else {
        bail!("unknown theme '{theme_name}'");
    };

    let count = cli.count_option.or(cli.count).unwrap_or(1);
    for joke in generator.generate(theme, count)? {
        writeln!(output, "{joke}")?;
    }
    Ok(())
}
