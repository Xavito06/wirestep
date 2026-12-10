# Contributing to `wirestep`

Thank you for your interest in contributing to `wirestep`! This guide explains the pull-request workflow, mandatory verification commands, determinism guarantees, and API/schema stability rules enforced across the workspace.

---

## 1. Development Workflow

1. Fork the repository and create a focused branch from `main` (e.g., `feat/proto-ipv4`, `fix/arp-retry`, `docs/architecture`).
2. Keep pull requests scoped to one logical change with unit or integration tests covering new behavior and edge cases.
3. Follow [Conventional Commits](https://www.conventionalcommits.org/) for commit messages (e.g., `feat(wirestep-core): ...`, `fix(wirestep-gui): ...`, `test(wirestep-cli): ...`, `docs: ...`).
4. Ensure **LF (`\n`) line endings** on all text files (`.rs`, `.toml`, `.md`, `.yml`, `.sh`, `.svg`), enforced by `.gitattributes`. Avoid committing CRLF endings from Windows editors.
5. Keep `Cargo.lock` committed and intentionally updated whenever workspace dependencies change.

---

## 2. Mandatory Pre-PR Verification

Every pull request must pass the same checks run by [`.github/workflows/ci.yml`](.github/workflows/ci.yml) with **zero warnings and zero errors**:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

When touching GUI dependencies, also confirm that `eframe`, `egui`, and `egui_plot` resolve to a **single minor version** (`0.29.x`) with zero duplicates:

```bash
cargo tree -p wirestep-gui -i egui
```

When modifying Bash scripts under `validation/`, check syntax and verify zero CR (`\r`) bytes:

```bash
bash -n validation/check_ubuntu_vm.sh
```

---

## 3. Strict Determinism Policy (`wirestep-core`)

Identical `.toml` scenarios, PRNG seeds, and `CommandLog` inputs **must** produce byte-identical event sequences, CSV metrics, and `.pcap` captures across runs and platforms.

This invariant is enforced mechanically in CI via crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml):

| Category | Disallowed in `wirestep-core` | Required Deterministic Alternative |
| :--- | :--- | :--- |
| Collections | `std::collections::HashMap`, `std::collections::HashSet` | `std::collections::BTreeMap`, `std::collections::BTreeSet`, or indexed `Vec` |
| Wall-clock time | `std::time::Instant`, `std::time::SystemTime` | Logical `SimTime(u64)` (nanoseconds) |
| Non-seeded PRNG | `rand::rngs::ThreadRng`, `rand::thread_rng`, `rand::random`, `rand::SeedableRng::from_entropy` | Explicitly seeded `rand_chacha::ChaCha8Rng::seed_from_u64(seed)` |

**Important:**
* **Never place a `clippy.toml` or `.clippy.toml` at the workspace root.** Keeping `clippy.toml` strictly inside `crates/wirestep-core/` preserves `std::time::Instant` in `wirestep-gui` (used for the 4–6 ms/frame UI budget) while guarding `wirestep-core`.
* All crates enforce `#![forbid(unsafe_code)]`.

---

## 4. Crate Boundaries & Leaf-Module Confinement

To keep `wirestep-core` embeddable and fast to compile:

* **Zero CLI/GUI leakage:** `crates/wirestep-core/Cargo.toml` must never depend on `clap`, `eframe`, `egui`, `egui_plot`, or `rfd`.
* **Test oracle isolation:** `etherparse` belongs strictly in `[dev-dependencies]` of `wirestep-core`, never in `[dependencies]`.
* **Leaf-module confinement:** `toml`, `pcap-file`, and `csv` must only be imported from leaf modules (`scenario.rs` and `export/`), **never** from `des/` or `node/`. This keeps future opt-in Cargo feature flags (`default = ["toml", "pcap", "csv"]`) cleanly reversible in `v1.x` without introducing `#[cfg]` noise today.
* **No native `libpcap`:** all packet capture reading/writing uses pure Rust (`pcap-file`).

---

## 5. SemVer, `#[non_exhaustive]`, and Schema Compatibility

* **Curated public facade:** `crates/wirestep-core/src/lib.rs` exports the supported public API (`pub`); internal storage and engine internals stay `pub(crate)`. External and GUI inspection consumes read-only views (`NodeView`, `LinkView`) and shared `proto::decode`.
* **Forward-compatible public enums:** all evolving public enums (`TraceEvent`, `DropReason`, `SimCommand`, `ProtoError`, `ScenarioError`) must carry `#[non_exhaustive]` so minor `1.x` releases can add variants without breaking downstream `TraceSink` implementations.
* **Versioned `.toml` contracts:** both scenario files (`ScenarioSpec`) and recorded interactive logs (`CommandLogFile`) require an explicit `schema_version = 1` field and `#[serde(deny_unknown_fields)]` on flat structs/tagged enums (**never** combine `deny_unknown_fields` with `#[serde(flatten)]`). Any breaking change to the `.toml` format must increment `schema_version` and reject unsupported versions with a structured error.

---

## 6. Extending `wirestep`

Before adding new protocols, queue disciplines, node timers, or exporters, follow the four step-by-step *in-tree* recipes in **[ARCHITECTURE.md](ARCHITECTURE.md#4-in-tree-extension-recipes)**.

---

## 7. Licensing of Contributions

All contributions to `wirestep` are dual-licensed under `MIT OR Apache-2.0`, matching `[workspace.package].license` in [`Cargo.toml`](Cargo.toml). By submitting a pull request, you agree to license your contribution under both [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
