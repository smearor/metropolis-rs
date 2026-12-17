# metropolis-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/metropolis-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-Unlicense-dc0073.svg)](crates/metropolis/assets/FONT-LICENSE.txt)

The [Metropolis](https://github.com/dw5/Metropolis) typeface as
embedded font assets for the Smearor ecosystem — all 18 OpenType
variants compiled into the binary, ready for fontconfig registration
via `smearor-commons-font`.

## Usage

```toml
[dependencies]
metropolis = { git = "https://github.com/smearor/metropolis-rs", features = ["core"] }
```

```rust
// The design-system core set: regular, medium, bold.
smearor_commons_font::install_app("my-app", metropolis::METROPOLIS);

// Or the whole family (thin … black italic):
smearor_commons_font::install_app("my-app", metropolis::METROPOLIS_ALL);

// Or a hand-picked set:
smearor_commons_font::install_app(
    "my-app",
    &[metropolis::METROPOLIS_LIGHT, metropolis::METROPOLIS_SEMI_BOLD],
);
```

`EmbeddedFont { name, bytes }` entries are plain `include_bytes!`
constants — composable into any `&[EmbeddedFont]` table and equally
usable outside fontconfig (e.g. `ab_glyph::FontArc::try_from_slice`).

## Features

Each variant is its own feature — a binary only carries the weights
it declares (`default = []`):

| Feature | Constant |
|---|---|
| `core` | `METROPOLIS` (regular + medium + bold) |
| `all` | `METROPOLIS_ALL` plus every per-variant constant |
| `thin` … `black` | `METROPOLIS_<WEIGHT>` |
| `thin-italic` … `black-italic` | `METROPOLIS_<WEIGHT>_ITALIC` |

## Variants

| Weight | Upright | Italic |
|---|---|:-:|
| Thin | `METROPOLIS_THIN` | `METROPOLIS_THIN_ITALIC` |
| ExtraLight | `METROPOLIS_EXTRA_LIGHT` | `METROPOLIS_EXTRA_LIGHT_ITALIC` |
| Light | `METROPOLIS_LIGHT` | `METROPOLIS_LIGHT_ITALIC` |
| Regular | `METROPOLIS_REGULAR` | `METROPOLIS_REGULAR_ITALIC` |
| Medium | `METROPOLIS_MEDIUM` | `METROPOLIS_MEDIUM_ITALIC` |
| SemiBold | `METROPOLIS_SEMI_BOLD` | `METROPOLIS_SEMI_BOLD_ITALIC` |
| Bold | `METROPOLIS_BOLD` | `METROPOLIS_BOLD_ITALIC` |
| ExtraBold | `METROPOLIS_EXTRA_BOLD` | `METROPOLIS_EXTRA_BOLD_ITALIC` |
| Black | `METROPOLIS_BLACK` | `METROPOLIS_BLACK_ITALIC` |

`METROPOLIS` = regular + medium + bold · `METROPOLIS_ALL` = all 18 variants.

## License

- Crate source: [MIT](LICENSE)
- Metropolis font files: public domain
  ([Unlicense](crates/metropolis/assets/FONT-LICENSE.txt)), upstream
  at <https://github.com/dw5/Metropolis>
