# Dependency & Binary Size Reduction — 2026-11-23

Measured on homogeneous AMD Ryzen 5 5600G (`r5600g`, Linux, pinned CPU `4`, `nice -n 19`, `flock`).

## Changes Applied
- Replaced `crates_io_api = "0.12"` and `lazy_static = "1.5"` in [Cargo.toml](../Cargo.toml) with direct `ureq = "3"` (minimal `serde::Deserialize` response structs for `/api/v1/crates`, `/versions`, `/reverse_dependencies`) in [src/api.rs](../src/api.rs), eliminating the asynchronous `tokio`/`reqwest`/`hyper`/`h2`/`tower`/`quinn`/`icu` dependency subtree and fixing `reverse_dependencies` page merging from quadratic scans to `O(N)` `HashMap` indexing.
- Replaced `lazy_static!` in [src/api.rs](../src/api.rs) with `const std::sync::Mutex` and simplified [src/version.rs](../src/version.rs), [src/compile.rs](../src/compile.rs), and [src/ui.rs](../src/ui.rs) version metadata lookups.
- Enabled `[profile.release]` (`lto = true`, `codegen-units = 1`, `strip = true`) in [Cargo.toml](../Cargo.toml).
- Added [benches/api_parse.rs](../benches/api_parse.rs) (`zenbench`) exercising crates.io JSON deserialization into `cargo-copter`'s API types over a 60-version synthetic fixture matching live API structure.

## Before vs After (`r5600g`, `cargo build --release --bin cargo-copter`)

| Metric | BEFORE | AFTER | Delta |
| --- | ---: | ---: | ---: |
| `cargo tree --edges normal \| grep -c ' v'` | 353 | 142 | -211 (-59.8%) |
| `cargo-copter` binary (unstripped) | 11,250,288 B | — (stripped via profile) | — |
| `cargo-copter` binary (stripped) | 8,384,488 B | 5,420,936 B | -2,963,552 B (-35.3%) |
| `.text` section (`size`) | 7,949,444 B | 5,189,753 B | -2,759,691 B (-34.7%) |
| `.data` section (`size`) | 429,704 B | 226,137 B | -203,567 B (-47.4%) |
| Clean `--release` build time (`r5600g`, 6 jobs) | 3m 12s | 1m 59s | -1m 13s (-38.0%) |
| `api_parse` / `parse_crate_versions_60` | 99.7 ±7.4 µs (292 MiB/s) | 27.8 ±0.6 µs (1.02 GiB/s) | **3.59x faster** (-72.1%) |

## Verification
- `cargo clippy --all-targets -- -D warnings`: pass (0 warnings)
- `cargo fmt --check -p cargo-copter`: pass
- `cargo test --release --bins --tests --examples`: 67 unit tests + 17 `offline_integration` + 9 live `api_integration_test` pass
- Remote `r5600g` scratch cleaned after capture.
