<p align="center">
  <img src="assets/RustNorris.png" alt="Logo RustNorris" width="420">
</p>

<h1 align="center">RustNorris</h1>

<p align="center">
  <strong>Chuck Norris doesn't need a compiler. You do.</strong><br>
  <em>Memory safe. Thread safe. Norris safe.</em>
</p>

<p align="center">
  <a href="https://github.com/gotoo77/rustnorris/actions/workflows/ci.yml"><img src="https://github.com/gotoo77/rustnorris/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Licence MIT"></a>
</p>

RustNorris est un générateur procédural de blagues Chuck Norris écrit en Rust :
rapide, hors ligne et extensible avec de simples fichiers TOML.

- cinq thèmes intégrés : `anime`, `dev`, `games`, `movies` et `music` ;
- génération reproductible avec une seed ;
- plusieurs blagues en une commande ;
- thèmes personnalisés sans recompilation ;
- deux binaires équivalents : `rustnorris` et `cnj`.

> [!IMPORTANT]
> RustNorris est un projet humoristique indépendant. Il n'est pas affilié à
> Chuck Norris et n'est pas officiellement approuvé par lui.

## Installation

Une toolchain Rust stable et Cargo sont nécessaires.

### Depuis GitHub

```bash
cargo install --git https://github.com/gotoo77/rustnorris
```

Cette commande installe le binaire principal `rustnorris` et son alias `cnj`.

### Depuis une copie locale

```bash
git clone https://github.com/gotoo77/rustnorris.git
cd rustnorris
cargo install --path .
```

## Utilisation

```bash
rustnorris                    # thème aléatoire
rustnorris dev                # thème précis
rustnorris dev 5              # cinq blagues
rustnorris --theme games      # syntaxe alternative
rustnorris -t dev -n 5        # options courtes
rustnorris --count 5          # cinq blagues, thème aléatoire
rustnorris --seed 42 dev      # résultat reproductible
rustnorris --list-themes      # thèmes disponibles
cnj music                     # alias court
```

La sortie contient uniquement les blagues, une par ligne. Le générateur ne fait
aucun accès réseau et conserve seulement un petit historique en mémoire pendant
le processus.

Dans `.bashrc`, après une bannière :

```bash
rustnorris
```

## Ajouter ou remplacer des thèmes

Définissez `RUSTNORRIS_THEMES_DIR` vers un dossier de fichiers `.toml` :

```bash
export RUSTNORRIS_THEMES_DIR="$HOME/.config/rustnorris/themes"
```

Un thème externe portant le même nom qu'un thème intégré le remplace. Les autres
sont ajoutés au catalogue. Sans cette variable, un dossier `themes/` dans le
répertoire courant est chargé s'il existe ; les thèmes intégrés restent le
fallback portable.

Chaque recette possède son propre vocabulaire. Cette localité empêche, par
exemple, une action de compilation d'être combinée avec un solo de guitare :

```toml
name = "robots"

[[recipes]]
template = "Quand Chuck Norris {action} {target}, {reaction}."

[recipes.slots]
action = ["reprogramme", "redémarre"]
target = ["un androïde", "le robot sentinelle"]
reaction = ["le firmware s'excuse", "les trois lois demandent une pause"]
```

Les placeholders `{nom}` doivent correspondre exactement aux clés de `slots`,
et chaque liste doit contenir au moins une valeur non vide.

## Qualité

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

La CI GitHub exécute ces trois contrôles à chaque push et pull request.

## Licence

RustNorris est distribué sous licence [MIT](LICENSE).
