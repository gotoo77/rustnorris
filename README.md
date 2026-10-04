# rustnorris

Générateur procédural de blagues Chuck Norris : rapide, hors ligne et
extensible avec de simples fichiers TOML.

## Installation

```bash
cargo install --path .
```

Cette commande installe le binaire principal `rustnorris` et son alias `cnj`.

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
