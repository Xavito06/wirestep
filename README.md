<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/wirestep-lockup-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/brand/wirestep-lockup-light.svg" />
    <img alt="wirestep" src="assets/brand/wirestep-lockup-light.svg" width="340" />
  </picture>
</p>

<p align="center">
  <strong>Interactive, deterministic L2/L3 discrete-event network simulator in pure Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/Xavito06/wirestep/actions/workflows/ci.yml">
    <img alt="CI" src="https://github.com/Xavito06/wirestep/actions/workflows/ci.yml/badge.svg" />
  </a>
  <img alt="Rust MSRV 1.88" src="https://img.shields.io/badge/MSRV-1.88-orange" />
  <a href="LICENSE-MIT">
    <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" />
  </a>
</p>

---

`wirestep` is an open-source, cross-platform network simulator that pairs a **deterministic Discrete-Event Simulation (DES) core** with a **native desktop GUI** and a **headless CLI**.

* **Deterministic L2/L3 modeling:** exact nanosecond logical clock (`SimTime(u64)`), total event ordering `(time_ns, seq)`, seeded `ChaCha8Rng`, full-duplex link serialization ($t_{\text{tx}}$) and propagation delay ($d_{\text{prop}}$), finite `pfifo` (*tail-drop*) queues, and custom RFC-compliant binary codecs (Ethernet II, ARP, IPv4, ICMPv4, UDP).
* **Git-friendly declarative scenarios:** topologies and replayable interactive command logs live in versioned plain-text `.toml` files (`schema_version = 1`), with zero binary project formats.
* **Wireshark & quantitative interoperability:** streaming $O(1)$-RAM `.pcap` export (nanosecond precision, `LINKTYPE_ETHERNET`, zero native `libpcap` dependency) and CSV metrics (`packets.csv`, `queue_series.csv`, `summary.csv`) for cross-checking against $D/D/1/K$ analytical models and Linux `tc`/`netem`.
* **Native interactive GUI:** `egui`/`eframe` desktop app featuring a logarithmic simulated-time scale (`10 µs/s`–`100 ms/s`), deterministic timeline rewind from $t=0$ over `CommandLog`, live packet header trees, MAC/ARP/route table inspection, and queue occupancy plots.

---

## Why `wirestep`? (State-of-the-Art Comparison)

Existing tools force a trade-off between proprietary closed black boxes (Cisco Packet Tracer), headless C++ research frameworks (`ns-3`), privileged Linux/VM emulators (GNS3, Mininet, Kathará, CORE), and simplified didactic tools without finite-queue or `.pcap` fidelity (Filius).

For the full 7-tool comparative matrix, 3-dimensional positioning chart on an auditable rubric, MVP requirements (`FR1–FR8`, `NFR1–NFR5`), and 16 verified academic references, see **[docs/sota_comparison.md](docs/sota_comparison.md)**.

---

## Workspace Overview

`wirestep` is structured as a 3-crate Cargo workspace (`resolver = "2"`, `edition = "2021"`, `#![forbid(unsafe_code)]`):

| Crate | Kind | Responsibility |
| :--- | :--- | :--- |
| [`crates/wirestep-core`](crates/wirestep-core) | Library | Pure deterministic DES engine, L2/L3/L4 codecs, node state machines, versioned `.toml` loader, and streaming `.pcap`/CSV sinks. Zero CLI or GUI dependencies; mechanically guarded by crate-local [`clippy.toml`](crates/wirestep-core/clippy.toml). |
| [`crates/wirestep-cli`](crates/wirestep-cli) | Binary | Headless `clap 4.5` runner (`run` and `bench` subcommands) for reproducible batch experiments, `.pcap`/CSV export, and scalability benchmarks. |
| [`crates/wirestep-gui`](crates/wirestep-gui) | Binary | Native desktop application built on `eframe`/`egui`/`egui_plot 0.29` and `rfd 0.15`, running a single-threaded 4–6 ms/frame simulation budget. |

See **[ARCHITECTURE.md](ARCHITECTURE.md)** for module boundaries, dependency invariants, and *in-tree* extension recipes.

---

## Prerequisites

* **Rust toolchain:** stable Rust **1.88 or newer** (`rustfmt` and `clippy` components recommended).
* **Windows:** no extra native libraries required (`libpcap` is not needed).
* **Linux (Debian / Ubuntu):** building `wirestep-gui` requires GTK3/XCB/OpenSSL development headers:

```bash
sudo apt-get update
sudo apt-get install -y \
  pkg-config \
  libgtk-3-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libxkbcommon-dev \
  libssl-dev
```

---

## Quickstart

```bash
# Format check, strict workspace linting (with wirestep-core determinism guard), and tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Build optimized binaries
cargo build --workspace --release

# Inspect CLI contract
cargo run -p wirestep-cli -- --help

# Launch desktop GUI shell
cargo run -p wirestep-gui
```

### Linux Validation Environment Preflight

If you plan to run the Linux `ip netns` / `tc` / `tshark` validation harness on an Ubuntu host or VM, verify prerequisites upfront with the idempotent preflight script:

```bash
sudo ./validation/check_ubuntu_vm.sh
```

---

## Project Status

* **Current version:** `0.1.0` — Phase 1 workspace scaffolding, determinism lint guard, cross-platform GitHub Actions CI, Ubuntu validation preflight, State-of-the-Art comparison, and open-source repository hygiene are in place.
* **Upcoming milestones:** DES engine + L2/L3 codecs + `wirestep-cli` execution (`v0.2.0`), Switch L2 + finite `pfifo` + UDP + `.pcap`/CSV sinks (`v0.3.0`), interactive `wirestep-gui` canvas/timeline/inspector (`v0.4.0`), and full Linux/analytical validation (`v1.0.0`).

Track progress and versioning rules in **[CHANGELOG.md](CHANGELOG.md)**.

---

## Contributing

Contributions are welcome! Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** for the PR workflow, required CI checks, `wirestep-core` determinism rules, and SemVer/`schema_version` policies, and **[ARCHITECTURE.md](ARCHITECTURE.md)** for step-by-step recipes to add protocols, queue disciplines, node timers, or trace exporters.

---

## License

Licensed under either of:

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `wirestep` by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
