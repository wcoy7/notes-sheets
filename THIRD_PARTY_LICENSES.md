# Third-Party Licenses

Omabinder itself is licensed under the [MIT License](LICENSE).

This project uses the following direct open-source Rust crates (versions and licenses verified from `cargo metadata`):

| Crate | Version | License | Repository |
| --- | --- | --- | --- |
| `calamine` | `0.40.0` | MIT | <https://github.com/tafia/calamine> |
| `mysql` | `28.0.4` | MIT / Apache-2.0 | <https://github.com/blackbeam/rust-mysql-simple> |
| `odbc-api` *(optional `odbc` feature)* | `30.1.0` | MIT | <https://github.com/pacman82/odbc-api> |
| `postgres` | `0.19.15` | MIT OR Apache-2.0 | <https://github.com/rust-postgres/rust-postgres> |
| `rune` *(incl. `rune-spell`)* | `0.0.1` *(git rev `9dea0fb`)* | MIT | <https://github.com/anomalyco/rune> |
| `rusqlite` *(bundled SQLite)* | `0.44.0` | MIT *(SQLite is Public Domain)* | <https://github.com/rusqlite/rusqlite> |
| `serde` | `1.0.230` | MIT OR Apache-2.0 | <https://github.com/serde-rs/serde> |
| `serde_json` | `1.0.157` | MIT OR Apache-2.0 | <https://github.com/serde-rs/json> |
| `snap` | `1.1.2` | BSD-3-Clause | <https://github.com/BurntSushi/rust-snappy> |
| `tiberius` | `0.13.0` | MIT / Apache-2.0 | <https://github.com/prisma/tiberius> |
| `tokio` | `1.55.0` | MIT | <https://github.com/tokio-rs/tokio> |
| `tokio-util` | `0.7.20` | MIT | <https://github.com/tokio-rs/tokio> |
| `ureq` | `3.6.0` | MIT OR Apache-2.0 | <https://github.com/algesten/ureq> |
| `zip` | `9.10.1` | MIT | <https://github.com/zip-rs/zip2> |

## Optional System Tools & Libraries

- **unixODBC** *(only when built with `--features odbc`)* — LGPL-2.1+
- **GitHub CLI (`gh`)** *(used externally for build provenance attestation verification)* — MIT
- **System dictionary** *(`/usr/share/dict/words`, read optionally if installed on the user's OS)* — not bundled with Omabinder.

## Notes

- Barcode & QR Code encoders (`src/barcode.rs`), Slide Decks (`src/deck.rs`), Flash Cards (`src/cards.rs`), and the built-in spell checker (`src/spell.rs`) are implemented directly in pure Rust with no additional third-party dependencies.
- Transitive crate licenses are recorded in `Cargo.lock` and each crate's upstream repository.
