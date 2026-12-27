# Changelog

All notable changes to `wirestep` are documented in this file (see [README.md](README.md) for project overview and current status).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Versioning & Schema Compatibility Policy

* **Pre-1.0 (`0.x.y`):** Minor versions (`0.1.0`–`0.4.0`) mark MVP milestone releases (patch versions `0.x.y` cover pre-release fixes). In `0.1.x`, `wirestep-core` exports only `CORE_VERSION`; as simulation APIs are introduced in `0.2.0+`, public items will sit behind a `pub` facade with `#[non_exhaustive]` on evolving public enums, though breaking changes may still occur before `1.0.0`.
* **Stable (`1.0.0+`):** Once `1.0.0` is tagged, public Rust APIs in `wirestep-core` and the `wirestep-cli` CLI contract (subcommands, flags, and exit codes) follow SemVer: backwards-compatible additions increment `MINOR`, backwards-compatible bug fixes increment `PATCH`, and breaking changes increment `MAJOR` (GUI visual layout is outside SemVer).
* **TOML `schema_version` policy (`0.2.0+`):** Starting when the `.toml` loader ships in `0.2.0`, both scenario and command-log `.toml` files will require an explicit integer `schema_version` field (starting at `1`) and reject unknown keys. Breaking schema changes (including new fields rejected by older `0.2.0+` binaries) will increment `schema_version`, and `0.2.0+` binaries will reject unsupported versions with a typed `ScenarioError` (see [CONTRIBUTING.md](CONTRIBUTING.md) for contributor implementation rules).

---

## [Unreleased]

### Changed
* **CI supply-chain enforcement & Dependabot guards (`.github/workflows/ci.yml`, `.github/dependabot.yml`, `deny.toml`, `Cargo.toml`, `crates/*/Cargo.toml`):** wired `EmbarkStudios/cargo-deny-action@v2` (`--all-features --locked check`) into CI, set workspace-wide `publish = false` with `allow-wildcard-paths = true` in `deny.toml`, configured Dependabot `ignore` rules to prevent minor/major bumps on minor-locked `egui`/`eframe`/`egui_plot`/`rfd` and `rand`/`rand_chacha`, switched Cargo workspace to `resolver = "3"`, added `[profile.release]` (`overflow-checks = true`, `lto = "thin"`, `strip = "symbols"`), and ignored `/dist` in `.gitignore`.
* **Release runner pinning & Ubuntu preflight hardening (`.github/workflows/release.yml`, `validation/check_ubuntu_vm.sh`):** pinned Linux release builds to `ubuntu-24.04` (avoiding `ubuntu-22.04` retirement and floating `ubuntu-latest` drift) and extended `check_ubuntu_vm.sh` to report OS/kernel, warn on pre-24.04 Ubuntu for prebuilt binaries, verify `cc`, and validate `cargo`/`rustc >= 1.89.0` while resolving `$SUDO_USER`'s `~/.cargo/bin`.
* **CLI validation & core import-boundary test hardening (`crates/wirestep-cli/src/main.rs`, `crates/wirestep-cli/tests/cli_contract.rs`, `crates/wirestep-core/tests/workspace_deps_smoke.rs`):** validated `--pcap-iface` against `<node>:<iface>` in `clap`, tightened `--help` subcommand assertions to inspect the `Commands:` table, and upgraded the core import-confinement scanner to strip comments/string literals and enforce identifier boundaries.

---

## [0.1.3] - 2026-12-25

Pre-Phase 2 hardening and tooling readiness: 15-rule determinism lints + `float_arithmetic` denial, centralized `[workspace.lints]` with `missing_docs` / stdio guards in `wirestep-core`, Dependabot + `cargo-deny` supply-chain policy, TOML-safe CLI seed bounds, rustdoc CI gate, Ubuntu preflight updates, and R1–R5 specification alignment.

### Added
* **Expanded `wirestep-core` determinism guardrails (`crates/wirestep-core/src/lib.rs`, `crates/wirestep-core/clippy.toml`, `crates/wirestep-core/tests/workspace_deps_smoke.rs`):** enabled crate-root `#![deny(clippy::float_arithmetic)]` and `#![warn(missing_docs, clippy::print_stdout, clippy::print_stderr)]` in `wirestep-core`, extended disallowed methods from 12 to 15 paths (`rand::Rng::gen_bool`, `rand::Rng::gen_range`, and `std::env::var`), added `src/ids.rs` to the `ipnet` import-confinement check, and updated the `.pcapng` smoke test to verify explicit `Endianness::Little`, `fid`/`parent`/`dg` comments, and `IsbIfDrop(0)` + `IsbOsDrop(0)`.
* **Centralized `[workspace.lints]` (`Cargo.toml`, `crates/wirestep-{core,cli,gui}/Cargo.toml`):** consolidated `unsafe_code = "forbid"` and `clippy::{dbg_macro, todo, unimplemented} = "warn"` at workspace root with `[lints] workspace = true` in all three crates (verified by `workspace_deps_smoke.rs`).
* **Rustdoc CI gate (`.github/workflows/ci.yml`):** added `RUSTDOCFLAGS="-D warnings" cargo doc -p wirestep-core --no-deps --locked` on Linux CI.
* **Supply-chain & dependency hygiene (`.github/dependabot.yml`, `deny.toml`):** added grouped weekly Dependabot updates for `cargo` and `github-actions`, plus a `cargo-deny` policy aligned with `MIT OR Apache-2.0` and the workspace's transitive licenses.

### Changed
* **TOML-safe CLI seed range (`crates/wirestep-cli/src/main.rs`, `crates/wirestep-cli/tests/cli_contract.rs`):** bounded `--seed` in `run` and `bench` to `0..=i64::MAX` (using `i64::MAX.cast_unsigned()`) so CLI overrides stay representable in TOML integer fields, with integration test coverage.
* **Idiomatic Rust polish across crates (`crates/wirestep-{core,cli,gui}/src/*`, `crates/wirestep-core/tests/workspace_deps_smoke.rs`):** documented `wirestep_core::CORE_VERSION`, replaced `#[allow]` with `#[expect(..., reason = "...")]` in integration tests, narrowed internal `wirestep-gui` helpers to private visibility with `#[derive(Debug)]` on `WireStepApp`, and surfaced file-dialog thread spawn errors to `stderr`.
* **Ubuntu preflight & Linux CI dependencies (`validation/check_ubuntu_vm.sh`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `README.md`):** added `traceroute`, `ping`, and Linux `bridge` (`br0`) verification to the Ubuntu VM preflight, removed unused `libgtk-3-dev`/`libssl-dev` (`gtk+-3.0`/`openssl`) build requirements, and hardened the single-`egui` CI check.
* **Pre-Phase 2 architecture & specification alignment (`ARCHITECTURE.md`, `CONTRIBUTING.md`, `README.md`, `docs/sota_comparison.md`):** integrated R1–R5 audit contracts ahead of Phase 2 (`EventClass` ordering with `ApplyCommand` as merge-only priority, horizon-clamped `run_until`, `inject -> Result<(), EngineError>` truncating at `cmd_cursor`, `ChaCha8Rng::set_stream` per `(link_id, dir)` with integer `loss_ppm`, `src/ids.rs` + `PortRef`, `FrameId`/`DatagramId`, `TraceEvent::{FrameEnqueued, FrameConsumed, ArpParked, NodeDrop, QueueLenChanged, DatagramDelivered { frame_id, .. }, PingTimeout}` with strict 1-terminal-event `on_frame` contract, `DropReason::NoEgress`, idempotent `CutLink`/`RestoreLink`, Linux-aligned `Router` `LPM+iface_up -> TTL` order + non-local L2 broadcast drop + silent ARP flush on link down, RFC 826 merge-flag + drop-oldest ARP queue, implicit `Host` UDP sink, inclusive `>=` `Switch` aging with anti-duplicate `sweep_scheduled_at`, strict `scenario.rs` bounds, `Play` + seek `run_until_budget` time-slicing and lazy `QueueHistoryBuffer`).

---

## [0.1.2] - 2026-12-14

Pre-Phase 2 hardening: `.pcapng` CLI contract alignment, Windows release GUI subsystem, release tag verification, and expanded workspace/preflight guards.

### Added
* **Static `clap` CLI schema test (`crates/wirestep-cli/src/main.rs`):** added inline `verify_cli_definition` (`Cli::command().debug_assert()`) alongside module-level `//!` documentation across all three crate roots (`wirestep-core`, `wirestep-cli`, `wirestep-gui`).
* **Release tag consistency check (`.github/workflows/release.yml`):** verifies `github.ref_name` matches `v<workspace.package.version>` from `Cargo.toml` before running tests and building release archives.
* **CI concurrency policy (`.github/workflows/ci.yml`):** cancels superseded pull-request runs automatically without interrupting `main` branch builds.
* **Core `ipnet` layering check (`crates/wirestep-core/tests/workspace_deps_smoke.rs`):** scans `src/des/` and `src/proto/` to prevent accidental `ipnet` imports in kernel/codec layers ahead of Phase 2.

### Changed
* **CLI `.pcapng` & benchmark contract (`crates/wirestep-cli/src/main.rs`, `crates/wirestep-cli/tests/cli_contract.rs`):** aligned `run` flags with the unified `.pcapng` specification (`--pcap-out <file.pcapng>` now works standalone to capture all interfaces, with optional `--pcap-iface <node:iface>` requiring `--pcap-out`, replacing `--pcap-link`), and switched `bench --repeats` to `NonZeroUsize` so `--repeats 0` is rejected at parse time.
* **Workspace version smoke test (`crates/wirestep-core/tests/workspace_deps_smoke.rs`):** validates `wirestep_core::CORE_VERSION` dynamically against `[workspace.package].version` in root `Cargo.toml` and asserts 3-part numeric SemVer formatting instead of a hardcoded version literal.
* **Ubuntu preflight library checks (`validation/check_ubuntu_vm.sh`):** expanded `pkg-config --exists` to verify `xcb-render`, `xcb-shape`, `xcb-xfixes`, and `openssl` in addition to `gtk+-3.0` and `xkbcommon`.

### Fixed
* **Windows release GUI console suppression & dialog thread safety (`crates/wirestep-gui/src/main.rs`):** added `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so Windows `--release` binaries do not spawn an empty console window behind the GUI, and switched background `rfd` dialog launching to a named `thread::Builder` that handles spawn errors without panicking.
* **CI single-`egui` diagnostic & doc nomenclature (`.github/workflows/ci.yml`, `CONTRIBUTING.md`, `CHANGELOG.md`):** guarded `grep -Ec '^egui v'` with `|| true` so a zero-match case prints the explicit diagnostic under `pipefail`, and updated remaining `.pcap` / `PcapSink` references to `.pcapng` / `PcapNgSink`.

---

## [0.1.1] - 2026-12-13

Phase 1 architecture, determinism, CI/release, validation preflight, GUI responsiveness, and State-of-the-Art hardening.

### Added
* **Expanded SOTA analysis (`docs/sota_comparison.md`):** added **`OMNeT++` (+ `INET`)** as an 8th reference tool in the comparative matrix and 3D positioning chart (with verified academic citations [16], [17]), and documented **Containerlab** in Section 2 alongside container-based emulators.
* **Automated determinism & boundary smoke tests (`crates/wirestep-core/tests/workspace_deps_smoke.rs`):** added assertions verifying `wirestep-cli` GUI isolation, compile-time exclusion of `getrandom` across all targets for `wirestep-core`, canonical `rand_core::*` / `std::hash::RandomState` rules in `clippy.toml`, and source-tree import confinement (`toml`, `pcap_file`, `csv` barred outside boundary modules).
* **Headless GUI responsiveness tests (`crates/wirestep-gui/src/main.rs`):** added unit tests covering non-blocking background file-dialog polling, selection preservation on cancel, and zero continuous repaints while idle.

### Changed
* **Compile-time OS-entropy exclusion & Clippy guardrails (`Cargo.toml`, `crates/wirestep-core/clippy.toml`):** disabled `default-features` on `rand` and `rand_chacha` so `getrandom` and OS-seeded RNG APIs are excluded from `wirestep-core` at compile time (preserving WebAssembly target compatibility), and expanded `clippy.toml` to 12 disallowed paths including canonical `rand_core::SeedableRng::from_entropy`, `rand_core::OsRng`, `rand::rngs::OsRng`, and `std::hash::RandomState`.
* **CI & release workflow enforcement (`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `Cargo.toml`):** enforced `--locked` across all Cargo commands, aligned workspace MSRV to `1.89` (matching Linux transitive dependency `zbus 5.19.0 -> uuid 1.29.3`) with CI MSRV verification (`cargo +1.89.0 check --workspace --all-targets --locked`), single-`egui` minor-version check, `validation/*.sh` LF/`bash -n`/`shellcheck` validation, and `--release` builds on Linux CI, and wired explicit `--target ${{ matrix.target }}` builds into `release.yml`.
* **Ubuntu validation preflight (`validation/check_ubuntu_vm.sh`):** required `ethtool` and disabled `tx`/`rx`/`tso`/`gso`/`gro` offloads on both temporary `veth` endpoints so `tcpdump`/`tshark` observe finalized checksums and MTU-sized frames.
* **Non-blocking GUI dialog & plot construction (`crates/wirestep-gui/src/main.rs`):** moved native `rfd` scenario picking off the `eframe` render thread via channel polling + reactive `request_repaint`, and eliminated the intermediate `Vec` clone when building `egui_plot::PlotPoints`.
* **Target MVP specification refinements (`docs/sota_comparison.md`, `ARCHITECTURE.md`):** unified capture export on `.pcapng` (`PcapNgSink` with `IfTsResol(9)` nanosecond timestamps, `IfName`, TX/RX `Flags`, causal `Comment` with `queue_wait_ns`, and `IsbIfDrop`, replacing legacy `.pcap`), added Phase 2–3 seeded DST invariant testing (`dst_invariants.rs`), passed `now: SimTime` into `QueueDiscipline` (with `enqueue_time_ns` on `QueuedFrame`), noted conditional Phase 4 Space-Time chart (`space_time.rs`), and refined per-packet one-way delay (`owd_ns`) in `packets.csv`, RFC 1624 incremental IPv4 TTL checksum update, and reference-counted `FrameBytes(Arc<[u8]>)` packet buffers.

---

## [0.1.0] - 2026-12-11

Phase 1 workspace scaffolding, determinism lint guard, CI/release automation, Ubuntu preflight script, State-of-the-Art comparison, and repository documentation.

### Added
* **Cargo 3-crate workspace (`resolver = "2"`, `edition = "2021"`, `rust-version = "1.88"`, `#![forbid(unsafe_code)]` on all three crate roots):**
  * `wirestep-core` library with `CORE_VERSION` constant export, declared `[dependencies]` (`serde`, `toml`, `ipnet`, `pcap-file`, `rand`, `rand_chacha`, `csv`, `thiserror`), `etherparse 0.17` isolated in `[dev-dependencies]` as a future codec test oracle, and [`crates/wirestep-core/tests/workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs) (6 tests verifying `CORE_VERSION`, `wirestep-core` manifest isolation from CLI/GUI/`etherparse`, crate-local `clippy.toml` rules without a workspace-root config, and `etherparse`/`pcap-file`/`ipnet`/`ChaCha8Rng` smoke paths).
  * Crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml) configuring `disallowed-types`/`disallowed-methods` (`std::collections::HashMap`, `std::collections::HashSet`, `std::time::Instant`, `std::time::SystemTime`, `rand::rngs::ThreadRng`, `rand::thread_rng`, `rand::random`, `rand::SeedableRng::from_entropy`), enforced as errors in CI via `-D warnings` while keeping `std::time::Instant` available to `wirestep-gui`.
  * `wirestep-cli` binary using `clap ^4.5`, with Phase 1 `run`/`bench` contract stubs (`--help`/`--version` exit `0`; valid stub invocations print a Phase 2 notice to `stderr` and exit `2`, sharing `clap`'s exit code until Phase 2) and [`crates/wirestep-cli/tests/cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs) integration tests.
  * `wirestep-gui` Phase 1 desktop shell on matching `eframe`/`egui`/`egui_plot 0.29` and `rfd 0.15` (native file dialogs), with embedded 256×256 window icon (`assets/brand/` also ships dark/light SVG brand lockups), dark theme lock, display-only `.toml` path picker, empty plot, `std::time::Instant` frame-time helper, and headless unit tests.
  * Committed `Cargo.lock` and LF-enforcing [`.gitattributes`](.gitattributes).
* **CI, releases & Linux validation preflight:**
  * [`.github/workflows/ci.yml`](.github/workflows/ci.yml) running `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` on Ubuntu Linux and Windows, plus `cargo fmt --all -- --check` on Ubuntu and `cargo build --workspace --release` on Windows.
  * [`.github/workflows/release.yml`](.github/workflows/release.yml) building and publishing Linux x86_64 (`.tar.gz`) and Windows x86_64 (`.zip`) GitHub Release archives (packaging `wirestep-cli` and `wirestep-gui` binaries) plus `SHA256SUMS.txt` on `v*` tags.
  * [`validation/check_ubuntu_vm.sh`](validation/check_ubuntu_vm.sh) Ubuntu VM preflight script (requiring root/`sudo`) checking `ip`, `tc`, `tcpdump`, `tshark`, `python3`, `matplotlib`, and `pkg-config` (`gtk+-3.0`, `xkbcommon` development libraries for full-workspace builds), and exercising a temporary `ip netns` `veth` pair with separated `tc htb+pfifo` and `netem` qdiscs plus `tc -s -j` JSON stats (cleaned up on exit).
* **Documentation & licensing:**
  * [`docs/sota_comparison.md`](docs/sota_comparison.md) covering 7 reference tools (Cisco Packet Tracer, GNS3, Mininet, `ns-3`, Filius, Kathará, CORE) with 15 academic references, a 12-criterion (3-dimension) rubric and positioning chart, and MVP `FR1–FR8`/`NFR1–NFR5` requirements.
  * Dual licenses ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)), [`README.md`](README.md), [`CONTRIBUTING.md`](CONTRIBUTING.md), [`ARCHITECTURE.md`](ARCHITECTURE.md), and `CHANGELOG.md`.

---

## Planned Roadmap

High-level upcoming milestones (see [README.md#project-status](README.md#project-status) and [ARCHITECTURE.md](ARCHITECTURE.md) for architecture and details):

* **Phase 2 (`0.2.0`):** `wirestep-core` deterministic Discrete-Event Simulation (DES) engine, streaming trace and read-only inspection APIs, Ethernet II / ARP / IPv4 / ICMPv4 codecs (`etherparse` differential oracle tests), `Host`/`Router`, `.toml` v1 scenario and `CommandLog` loader, `wirestep-cli` `run`/`bench` (and `--commands`) execution, and routing/ARP scenario `E1`.
* **Phase 3 (`0.3.0`):** L2 switch, finite `pfifo` tail-drop congestion modeling, core L2 broadcast-storm circuit breaker, UDP codec and Constant Bit Rate (CBR)/burst traffic generators, streaming `PcapNgSink`/`CsvSink` exporters connected to `wirestep-cli` export flags, and congestion (`E2`), fault-injection/storm (`E3`), and scalability (`E4`) validation scenarios.
* **Phase 4 (`0.4.0`):** Native `wirestep-gui` interactive topology canvas, logarithmic playback speed scale, `CommandLog` rewind scrubber, packet/table inspectors, and circuit-breaker status UI.
* **Phase 5 (`1.0.0`):** Cross-validation against analytical D/D/1/K queueing models and Linux `ip netns`/`tc`/`netem`, script-generated validation plots, and the stable `1.0.0` MVP release.

[Unreleased]: https://github.com/Xavito06/wirestep/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/Xavito06/wirestep/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/Xavito06/wirestep/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Xavito06/wirestep/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Xavito06/wirestep/releases/tag/v0.1.0
