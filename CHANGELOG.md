# Changelog

All notable changes to `wirestep` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Versioning & Schema Compatibility Policy

* **Pre-1.0 (`0.x.y`):** Minor versions (`0.1.0`, `0.2.0`, `0.3.0`, `0.4.0`) mark major milestone releases along the MVP roadmap. Public APIs in `wirestep-core` already follow curated facade boundaries (`pub` facade / `pub(crate)` internals) and `#[non_exhaustive]` on evolving public enums, though breaking refinements may occur before `1.0.0`.
* **Stable (`1.0.0+`):** Once `1.0.0` is tagged, public Rust APIs in `wirestep-core` strictly follow SemVer: backwards-compatible additions increment `MINOR`, bug fixes increment `PATCH`, and breaking changes increment `MAJOR`.
* **TOML `schema_version` policy:** Scenario files (`ScenarioSpec`) and recorded interactive command logs (`CommandLogFile`) carry a mandatory integer `schema_version` field (currently `schema_version = 1`) and deserialize with `#[serde(deny_unknown_fields)]`. Older binaries explicitly reject unknown future schema versions instead of silently ignoring fields; breaking schema changes increment `schema_version`.

---

## [Unreleased]

### Planned
* Phase 2 (`0.2.0`): `wirestep-core` deterministic DES engine (`ids`, `clock`, `qdisc::Pfifo`, `link`, `command`, `engine`), read-only `inspect` facade (`NodeView`/`LinkView`), Ethernet II / ARP / IPv4 / ICMPv4 codecs + `proto::decode` + `etherparse` oracle tests, `Host`/`Router`/`ArpTable`, `.toml` v1 loader, and `wirestep-cli` execution (`ping`/`traceroute`).
* Phase 3 (`0.3.0`): `Switch L2`, finite `Pfifo` tail-drop, UDP codec & CBR/burst generators, streaming `PcapSink` and `CsvSink`, and validation scenarios E2–E4.
* Phase 4 (`0.4.0`): Native `wirestep-gui` interactive topology canvas, logarithmic timeline, `CommandLog` rewind scrubber, header/table inspector, and L2 broadcast storm circuit breaker UI.
* Phase 5 (`1.0.0`): Cross-validation against analytical $D/D/1/K$ models and Linux `ip netns`/`tc`/`netem`, reproducible plots, and stable `1.0.0` release.

---

## [0.1.0] - 2026-12-11

### Added
* **Cargo 3-crate workspace (`resolver = "2"`, `edition = "2021"`, MSRV `1.88`):**
  * `wirestep-core` library with curated `CORE_VERSION` facade, `#![forbid(unsafe_code)]`, core production dependencies, and `etherparse 0.17` isolated strictly in `[dev-dependencies]`.
  * Crate-local `crates/wirestep-core/clippy.toml` mechanically blocking non-deterministic types and methods (`HashMap`, `HashSet`, `Instant`, `SystemTime`, `ThreadRng`, `rand::thread_rng`, `rand::random`, `rand::SeedableRng::from_entropy`) in `wirestep-core` only.
  * `wirestep-cli` binary with `clap 4.5` `run` and `bench` command contract and integration tests.
  * `wirestep-gui` binary with aligned `eframe`/`egui`/`egui_plot 0.29` and `rfd 0.15`, embedded 256×256 brand icon, dark theme lock, `std::time::Instant` frame-time helper, and headless unit tests.
  * Frozen `Cargo.lock` and LF-enforcing `.gitattributes`.
* **CI, releases & Linux validation preflight:**
  * `.github/workflows/ci.yml` running `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and Windows release build across Ubuntu Linux and Windows.
  * `.github/workflows/release.yml` building and publishing cross-platform Linux (`.tar.gz`) and Windows (`.zip`) release archives plus `SHA256SUMS.txt` on `v*` tags.
  * Idempotent `validation/check_ubuntu_vm.sh` preflight verifying `ip`, `tc`, separated `htb+pfifo` and `netem`, `tcpdump`, `tshark`, `matplotlib`, and Linux GUI development headers.
* **Documentation & open-source hygiene:**
  * `docs/sota_comparison.md` covering 7 reference tools (`Cisco Packet Tracer`, `GNS3`, `Mininet`, `ns-3`, `Filius`, `Kathará`, `CORE`) with 16 verified academic citations, 3D rubric positioning chart, and MVP `FR1–FR8`/`NFR1–NFR5` requirements.
  * Dual license texts (`LICENSE-MIT`, `LICENSE-APACHE`), `README.md`, `CONTRIBUTING.md`, `ARCHITECTURE.md`, and `CHANGELOG.md`.

[Unreleased]: https://github.com/Xavito06/wirestep/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Xavito06/wirestep/releases/tag/v0.1.0
