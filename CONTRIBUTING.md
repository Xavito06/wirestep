# Contributing to `wirestep`

`wirestep` is a 3-crate Cargo workspace (`wirestep-core`, `wirestep-cli`, `wirestep-gui`) for deterministic packet-level Discrete-Event Simulation (see [README.md](README.md) and [ARCHITECTURE.md](ARCHITECTURE.md)). This guide explains the pull-request workflow, mandatory verification commands, determinism guardrails, crate boundaries, and API/schema stability rules.

> **Current Status (`v0.1.0` — Phase 1 Scaffolding):** In `v0.1.0`, the workspace implements the 3-crate layout, `#![forbid(unsafe_code)]` on all crate roots, `wirestep_core::CORE_VERSION`, crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml), [`crates/wirestep-core/tests/workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs), `wirestep-cli` argument-contract stubs ([`crates/wirestep-cli/src/main.rs`](crates/wirestep-cli/src/main.rs), tested by [`cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs)), and the `wirestep-gui` desktop shell with headless unit tests. Sections 3–5 below distinguish active `v0.1.0` checks from Phase 2+ and post-`1.0.0` rules (see [`README.md#project-status`](README.md#project-status) for the Phases 1–5 roadmap); Section 6 points to planned Phase 2–3 extension blueprints.

---

## 1. Prerequisites & Development Workflow

* **Toolchain & system setup:** stable Rust **1.88 or newer** (`rust-version = "1.88"`, `edition = "2021"`) with `rustfmt` and `clippy` (`rustup component add rustfmt clippy`). Because CI runs latest stable Rust (`dtolnay/rust-toolchain@stable`) rather than pinned `1.88`, avoid post-1.88 language features, standard-library APIs, or MSRV-bumping dependencies (verify MSRV locally with `cargo +1.88 check --workspace` when needed). For Linux GUI development packages and headless core/CLI commands, see [`README.md#prerequisites`](README.md#prerequisites).
* **Branching & PRs:** Fork the repository, create a branch from `main` (e.g., `feat/proto-ipv4`, `fix/arp-retry`, `docs/architecture`), and target `main` in your pull request. For changes to crate boundaries, public APIs, or `.toml` schemas, open an issue or discussion first. Keep pull requests scoped to one logical change with unit or integration tests covering new behavior and edge cases.
* **Commit messages:** Follow [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `feat(wirestep-core): ...`, `fix(wirestep-gui): ...`, `test(wirestep-cli): ...`, `docs: ...`).
* **Line endings:** [`.gitattributes`](.gitattributes) enforces **LF (`\n`)** across text files (`* text=auto eol=lf`) and marks PNG assets as binary (`*.png binary`). Configure Windows editors to save LF so CRLF endings are not committed.
* **Workspace dependencies & `Cargo.lock`:** Declare external dependency versions under `[workspace.dependencies]` in root [`Cargo.toml`](Cargo.toml) (inherited via `.workspace = true`). Keep `Cargo.lock` committed and update it only alongside workspace dependency or version changes.
* **Memory safety:** Keep `#![forbid(unsafe_code)]` enabled on the crate roots (`src/lib.rs`, `src/main.rs`) of all three crates (`wirestep-core`, `wirestep-cli`, `wirestep-gui`).

---

## 2. Mandatory Pre-PR Verification

Every pull request must pass the combined CI verification commands from [`.github/workflows/ci.yml`](.github/workflows/ci.yml) (where Linux runs `fmt`/`clippy`/`test` and Windows runs `clippy`/`test`/`build --release`):

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

*Headless Linux contributors modifying only `wirestep-core` or `wirestep-cli` may run `cargo clippy -p wirestep-core -p wirestep-cli --all-targets -- -D warnings` and `cargo test -p wirestep-core -p wirestep-cli` locally and rely on CI to verify `wirestep-gui`.*

### Manual Conditional Checks (Not Run in `ci.yml`)

When modifying GUI dependencies, confirm that `eframe`, `egui`, and `egui_plot` resolve against a single `egui` `0.29.x` version (output must show one `egui v0.29.x` root tree with no second version):

```bash
cargo tree -p wirestep-gui -i egui
```

When modifying Bash scripts under `validation/` (Ubuntu preflight and Phase 5 harness scripts such as [`validation/check_ubuntu_vm.sh`](validation/check_ubuntu_vm.sh)), run the per-file syntax and CR-byte (`\r`) check in a POSIX shell (Git Bash or WSL on Windows), because `bash -n` checks only one script per invocation and does not reliably catch `\r` (for example, in shebangs, comments, or simple commands):

```bash
for f in validation/*.sh; do
  bash -n "$f" || exit 1
  if LC_ALL=C grep -q $'\r' "$f"; then
    echo "CR byte found in $f" >&2
    exit 1
  fi
done
```

---

## 3. Strict Determinism Policy (`wirestep-core`)

Identical `.toml` scenarios, PRNG seeds, and `CommandLog` inputs (Phases 2–4; see [`ARCHITECTURE.md`](ARCHITECTURE.md)) **must** produce identical event sequences and byte-identical CSV metrics and `.pcap` captures across runs and platforms.

Crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml) provides a static guardrail under `cargo clippy --workspace --all-targets -- -D warnings` blocking 8 non-deterministic `std`/`rand` APIs, and [`crates/wirestep-core/tests/workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs) asserts those 8 entries and the absence of any workspace-root `clippy.toml`/`.clippy.toml` during `cargo test --workspace`. Also avoid platform-dependent floating-point math, third-party hash maps, and non-deterministic tie-breaking in code and tests.

| Category | Disallowed in `wirestep-core` | Required Deterministic Alternative (Phase 2+, see [`ARCHITECTURE.md#2-crate--module-boundaries`](ARCHITECTURE.md#2-crate--module-boundaries)) |
| :--- | :--- | :--- |
| Collections | `std::collections::HashMap`, `std::collections::HashSet` | `std::collections::BTreeMap`, `std::collections::BTreeSet`, or indexed `Vec` |
| Wall-clock time | `std::time::Instant`, `std::time::SystemTime` | Logical `wirestep-core` `des::ids::SimTime(u64)` (nanoseconds) |
| Non-deterministic PRNG | `rand::rngs::ThreadRng`, `rand::thread_rng`, `rand::random`, `rand::SeedableRng::from_entropy` | `Engine`-managed `rand_chacha::ChaCha8Rng::seed_from_u64(seed)` (or deterministic sub-seeds derived from `Engine`) |

**Never place a `clippy.toml` or `.clippy.toml` at the workspace root.** Clippy resolves `clippy.toml` upward from each crate's `CARGO_MANIFEST_DIR`; placing disallow rules in a workspace-root config would apply them to sibling crates without local configs (`wirestep-gui` and `wirestep-cli`), blocking `std::time::Instant` in [`crates/wirestep-gui/src/main.rs`](crates/wirestep-gui/src/main.rs) (used for `frame_elapsed_ms` and the Phase 4 target 4–6 ms/frame simulation-stepping budget in [`ARCHITECTURE.md`](ARCHITECTURE.md)). Any workspace-root `clippy.toml`/`.clippy.toml` also fails `workspace_deps_smoke.rs`.

---

## 4. Crate Boundaries & Boundary-Module Confinement

To keep `wirestep-core` embeddable and decoupled from frontends and I/O formats (see [`ARCHITECTURE.md#2-crate--module-boundaries`](ARCHITECTURE.md#2-crate--module-boundaries)):

* **Zero CLI/GUI leakage (`wirestep-core` enforced in `v0.1.0`; `wirestep-cli` by code review):** [`crates/wirestep-core/Cargo.toml`](crates/wirestep-core/Cargo.toml) `[dependencies]` must never include `clap`, `eframe`, `egui`, `egui_plot`, or `rfd` (asserted by [`workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs)). Keep GUI crates (`eframe`, `egui`, `egui_plot`, `rfd`) out of [`crates/wirestep-cli/Cargo.toml`](crates/wirestep-cli/Cargo.toml) as well.
* **Test oracle isolation (enforced in `v0.1.0`):** `etherparse` belongs in `[dev-dependencies]` of `wirestep-core`, never in `[dependencies]` (asserted by `workspace_deps_smoke.rs`). In Phase 2+, `wirestep-core` will implement custom binary protocol codecs (`proto/`) and use `etherparse` solely as an independent differential test oracle.
* **Boundary-module confinement (Phase 2–3 code review):** Under `crates/wirestep-core/src/`, format/network crate imports are restricted 1-to-1 to their designated modules: `toml` only in `scenario.rs`, `pcap-file` and `csv` only in `export/`, and `ipnet` only in `node/` and `scenario.rs` (none of `toml`, `pcap-file`, or `csv` may be imported by `proto/`, `des/`, `node/`, `inspect.rs`, or `trace.rs`). Integration tests under `crates/wirestep-core/tests/` (such as `workspace_deps_smoke.rs`) are exempt. Because these crates are unconditional `[dependencies]` in `v0.1.0`, confinement relies on code review and preserves the option to gate them behind Cargo feature flags in future releases.
* **No native `libpcap`:** Do not add native `libpcap` dependencies. Phase 3 packet capture (`export/pcap.rs`) uses pure-Rust `pcap-file` (declared in root [`Cargo.toml`](Cargo.toml) and [`crates/wirestep-core/Cargo.toml`](crates/wirestep-core/Cargo.toml), and smoke-tested in `workspace_deps_smoke.rs`).

---

## 5. SemVer, `#[non_exhaustive]`, and Schema Compatibility

* **SemVer & changelog policy:** During pre-1.0 development (`0.x.y`, currently `0.1.0`), minor versions mark milestone releases and breaking changes may occur. Once `1.0.0` is tagged, public Rust APIs in `wirestep-core` and the `wirestep-cli` CLI contract follow SemVer (see [CHANGELOG.md](CHANGELOG.md); add entries for user-visible changes under `## [Unreleased]`).
* **Public API facade (Phase 2+):** In `v0.1.0`, [`crates/wirestep-core/src/lib.rs`](crates/wirestep-core/src/lib.rs) exports only `CORE_VERSION`. Starting in Phase 2, it will serve as the `pub` API facade hiding internal engine and node storage behind `pub(crate)`; external callers (including `wirestep-cli` and `wirestep-gui`) will consume read-only snapshots (`NodeView`, `LinkView`) and `proto::decode` (see [`ARCHITECTURE.md#2-crate--module-boundaries`](ARCHITECTURE.md#2-crate--module-boundaries)).
* **Forward-compatible public enums (Phase 2+):** Any public enum expected to gain variants across minor releases—including `TraceEvent`, `DropReason`, `SimCommand`, `ProtoError`, and `ScenarioError`—must carry `#[non_exhaustive]` so minor `1.x` additions do not break downstream `match` expressions (including implementations of the streaming `TraceSink` observer trait).
* **Versioned `.toml` contracts (Phase 2+):** Both scenario files (`ScenarioSpec`) and recorded interactive command logs (`CommandLogFile`, serialized from `CommandLog`) are loaded by `scenario.rs` and will require an explicit integer `schema_version` field (starting at `1`) alongside `#[serde(deny_unknown_fields)]` on flat structs and tagged enums. Never combine `deny_unknown_fields` with `#[serde(flatten)]`, which causes Serde deserialization failures; use explicit nested structs or shared fields instead. Because `deny_unknown_fields` causes older binaries to reject unrecognized keys, any breaking schema change (including adding fields) must increment `schema_version`, and `scenario.rs` must reject unsupported `schema_version` values with a structured `ScenarioError`.

---

## 6. Extending `wirestep`

Extensions are implemented in-tree rather than via external plugins. Before adding protocols, queue disciplines, node behaviors/timers, or streaming exporters, follow the planned Phase 2–3 blueprints in **[ARCHITECTURE.md#4-in-tree-extension-recipes](ARCHITECTURE.md#4-in-tree-extension-recipes)**.

---

## 7. Licensing of Contributions

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `wirestep` by you (as defined in the Apache-2.0 license) is dual-licensed under `MIT OR Apache-2.0` ([`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE)), matching `[workspace.package].license` in [`Cargo.toml`](Cargo.toml), without any additional terms or conditions.
