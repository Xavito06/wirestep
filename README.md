<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/wirestep-lockup-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/brand/wirestep-lockup-light.svg" />
    <img alt="wirestep" src="assets/brand/wirestep-lockup-light.svg" width="340" />
  </picture>
</p>

<p align="center">
  <strong>Interactive, deterministic L2/L3/L4 discrete-event network simulator with a pure-Rust simulation core.</strong>
</p>

<p align="center">
  <a href="https://github.com/Xavito06/wirestep/actions/workflows/ci.yml">
    <img alt="CI" src="https://github.com/Xavito06/wirestep/actions/workflows/ci.yml/badge.svg" />
  </a>
  <img alt="Rust MSRV 1.89" src="https://img.shields.io/badge/MSRV-1.89-orange" />
  <a href="#license">
    <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" />
  </a>
</p>

---

`wirestep` is an open-source network simulator (currently at **`v0.1.3` Phase 1 scaffolding**) targeting **Windows and Linux**, designed to pair a **deterministic Discrete-Event Simulation (DES) core** with a **native desktop GUI** and a **headless CLI**.

> **Current status (`v0.1.3`):** Only Phase 1 workspace scaffolding, compile-time and Clippy determinism guards, CI/release workflows, and CLI/GUI shells are implemented today; the simulation engine, codecs, exporters, and interactive GUI land across **`v0.2.0`–`v0.4.0`**, followed by cross-validation in **`v1.0.0`** (see [Project Status](#project-status)).

## Target MVP Capabilities

* **Deterministic L2/L3/L4 modeling:** integer nanosecond logical clock (`SimTime(u64)`), total event ordering `(time_ns, EventClass, seq)` with fixed command priority and a monotonic tie-breaking counter, and per-`(seed, link_id, dir)` seeded `ChaCha8Rng` streams with integer `loss_ppm` thresholds for probabilistic link loss. Models hosts, routers, and L2 switches over full-duplex links with serialization/propagation delay, finite packet-FIFO tail-drop queues (`pfifo`), and custom binary codecs (Ethernet II, ARP, IPv4, ICMPv4, UDP).
* **Version-controlled declarative scenarios:** plain-text `.toml` files (`schema_version = 1`) for network topologies and separate replayable `CommandLog` files recording timestamped commands (such as pings or link cuts), enabling line-oriented Git diffs.
* **Wireshark `.pcapng` & CSV metrics export:** streaming $O(1)$-RAM `.pcapng` export (single unified `PcapNgSink` over `pcap-file` with explicit `Endianness::Little`, supporting either a single interface via `--pcap-iface` or all topology interfaces, with `IfTsResol(9)` nanosecond timestamps, `LINKTYPE_ETHERNET`, `IfName` (`<node_id>:<iface_name>`), TX/RX direction flags `0b01`/`0b10`, causal packet comments `fid`/`parent`/`dg`/`qlen`/`qwait_us`, `IsbOsDrop(0)`/`IsbIfDrop` statistics, and zero native `libpcap` dependency) alongside CSV metrics (`queue_series.csv` in $O(1)$ streaming plus `packets.csv` and `summary.csv` with $O(N_{\text{datagrams}})$ per-datagram correlation). Outputs support cross-checking against deterministic finite-queue analytical models ($D/D/1/K$) and empirical Linux kernel network namespace references using `tc` (`htb+pfifo`) and `netem`.
* **Native interactive GUI:** `egui`/`eframe` desktop app with a logarithmic time scale (`10 µs`–`100 ms` of simulated time per wall-clock second), live packet header trees, MAC/ARP/route table inspection, and queue occupancy plots. Interactive user actions are recorded into `CommandLog`, enabling deterministic timeline rewind by resetting to $t=0$ and replaying logged commands up to the target timestamp.

---

## Why `wirestep`? (State-of-the-Art Comparison)

Eight surveyed reference tools illustrate distinct trade-offs: closed-source simulators (Cisco Packet Tracer), research DES frameworks (`ns-3` headless and `OMNeT++` + `INET` under a non-commercial Academic Public License without interactive backward rewind), Linux-kernel/container/VM emulators (GNS3, Mininet, Kathará, CORE—alongside modern `.clab.yml` orchestrators like Containerlab), and didactic tools without configurable finite queues or `.pcap`/`.pcapng` export (Filius). `wirestep` targets the gap between them by combining unprivileged Windows/Linux execution, deterministic finite-queue DES modeling, `.pcapng` export, and an interactive GUI with live rewind under `MIT OR Apache-2.0`.

For the full 8-tool comparative matrix, 12-criterion binary rubric and positioning chart, MVP requirements (`FR1–FR8`, `NFR1–NFR5`), and 17 academic references, see **[docs/sota_comparison.md](docs/sota_comparison.md)**.

---

## Workspace Overview

`wirestep` is structured as a 3-crate Cargo workspace (`resolver = "3"`, `edition = "2021"`, `publish = false`) enforcing `unsafe_code = "forbid"` centrally via `[workspace.lints]` (inherited by all three crates):

| Crate | Kind | Current State (`v0.1.3`) | Target Responsibility (`v0.2.0`–`v0.4.0`) |
| :--- | :--- | :--- | :--- |
| [`crates/wirestep-core`](crates/wirestep-core) | Library | Exports `CORE_VERSION`; zero CLI/GUI dependencies, `rand`/`rand_chacha` compiled with `default-features = false` (excluding `getrandom` and OS-entropy RNGs across all targets), and crate-root `#![deny(clippy::float_arithmetic)]`. Under `cargo clippy -- -D warnings`, crate-local [`clippy.toml`](crates/wirestep-core/clippy.toml) blocks 15 non-deterministic paths (`HashMap`, `HashSet`, `RandomState`, `Instant`, `SystemTime`, `std::env::var`, `ThreadRng`, `OsRng`, `thread_rng`, `random`, `from_entropy`, `gen_bool`, `gen_range`), and [`workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs) verifies manifest isolation, entropy exclusion, lint entries, and boundary-module/layer import confinement. | Deterministic DES engine, L2/L3/L4 codecs, node state machines, versioned `.toml` loader, seeded DST invariant suite, and streaming `.pcapng`/CSV exporters (`v0.2.0`–`v0.3.0`). |
| [`crates/wirestep-cli`](crates/wirestep-cli) | Binary | `clap ^4.5` `run`/`bench` CLI contract stubs (`--pcap-out` with optional `--pcap-iface`, `--repeats >= 1` via `NonZeroUsize`; `--help`/`--version` exit `0`; valid invocations exit `2` with a Phase 2 stub notice on `stderr`), verified by an inline `clap` schema test and [`cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs). | Headless runner for reproducible `run` batch experiments, optional `--commands` replay, and `bench` throughput runs (`v0.2.0`), plus CLI `.pcapng`/CSV export flags (backed by `wirestep-core` exporters) and multi-node scalability benchmarks (`v0.3.0`). |
| [`crates/wirestep-gui`](crates/wirestep-gui) | Binary | `eframe`/`egui`/`egui_plot 0.29` and `rfd 0.15` (non-blocking background native file dialogs) Phase 1 shell with embedded window icon, Windows `--release` GUI subsystem, dark theme lock, display-only `.toml` path picker, empty plot, reactive idle sleep (0 % continuous repaint), frame-time readout, and 8 headless unit tests. | Interactive topology canvas, time-sliced shadow-`Engine` timeline rewind (6–8 ms/frame), packet/table inspectors, 4–6 ms/frame `Play` simulation budget, and conditional Space-Time packet sequence view (`v0.4.0`). |

See **[ARCHITECTURE.md](ARCHITECTURE.md)** for module boundaries, dependency invariants, and planned Phase 2–3 in-tree extension blueprints.

---

## Prerequisites

* **Rust toolchain:** stable Rust **1.89 or newer**. The `rustfmt` and `clippy` components are required for the formatting and linting checks below (`rustup component add rustfmt clippy`).
* **Windows:** MSVC C++ Build Tools (standard Rust toolchain requirement); no extra native networking libraries (`libpcap` is not needed).
* **Linux (Debian / Ubuntu):** Minimal VMs lacking a C linker need `build-essential` for any Rust build. CI ([`ci.yml`](.github/workflows/ci.yml)) and release ([`release.yml`](.github/workflows/release.yml)) workflows install `pkg-config`, XCB, and `xkbcommon` development packages when building the full workspace including `wirestep-gui`:

  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    pkg-config \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev
  ```

  At runtime on Linux, `cargo run -p wirestep-gui` requires a graphical display server and an XDG Desktop Portal daemon (`xdg-desktop-portal`, used by `rfd 0.15` for native file dialogs). On headless Linux environments without GUI packages, lint and test the core and CLI alone:

  ```bash
  cargo clippy -p wirestep-core -p wirestep-cli --all-targets -- -D warnings
  cargo test -p wirestep-core -p wirestep-cli
  ```

* **macOS:** unsupported in `v0.1.3` (untested in CI).

---

## Quickstart

Run from the repository root (`git clone https://github.com/Xavito06/wirestep.git && cd wirestep`):

```bash
# Format check, strict workspace linting (with wirestep-core determinism guard), and tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# Inspect v0.1.3 CLI contract
cargo run -p wirestep-cli --locked -- --help

# Launch v0.1.3 desktop GUI shell (requires a graphical display)
cargo run -p wirestep-gui --locked

# Build release binaries
cargo build --workspace --release --locked
```

### Linux Validation Environment Preflight (Optional — Ubuntu, Phase 5 Validation)

General contributors do not need this step in `v0.1.3`; the Linux `ip netns` / `tc` / `tshark` cross-validation harness lands in **Phase 5 (`v1.0.0`)**. Running [`validation/check_ubuntu_vm.sh`](validation/check_ubuntu_vm.sh) on an Ubuntu host or VM requires Linux kernel modules (`veth`, `sch_htb`, `sch_netem`—often absent on default WSL2 kernels) and root network-namespace privileges (`sudo` / `EUID=0`—restricted in unprivileged containers). Install the validation tools alongside the Linux GUI packages above, then run the preflight script:

```bash
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y iproute2 ethtool tcpdump tshark python3 python3-matplotlib
sudo ./validation/check_ubuntu_vm.sh
```

The script logs the detected OS/kernel (recommending Ubuntu 24.04 LTS to match the `ubuntu-24.04` GitHub Release binaries) and checks for `ip`, `tc`, `ethtool`, `traceroute`, `ping`, `cc`, `cargo`/`rustc >= 1.89.0` (resolving `$SUDO_USER`'s `~/.cargo/bin` under `sudo`), `tcpdump` (verifying `--time-stamp-precision=nano` support), `tshark`, `nproc >= 2`, `taskset`/`chrt`, `python3`, the Python `matplotlib` module, and `pkg-config` plus `xkbcommon`/XCB headers (exiting `1` if missing so the validation VM can also run full `--workspace` builds/tests). Root privileges (`sudo`) are required to create a temporary `ip netns` namespace, disable `tx`/`rx`/`tso`/`gso`/`gro` offloads on `veth` endpoints via `ethtool`, attach `tc htb+pfifo` (rate-limited finite packet-FIFO) and `netem` (delay emulation) qdiscs, verify `tc -s -j` JSON stats, and delete the temporary namespace on exit.

---

## Project Status

* **Current version (`v0.1.3` — Phase 1):** 3-crate Cargo workspace scaffolding, centralized `[workspace.lints]`, `wirestep-core` compile-time OS-entropy exclusion + Clippy determinism guard and smoke tests, `.pcapng`-aligned `wirestep-cli` stubs, non-blocking `wirestep-gui` shell, Windows/Linux `--locked` + MSRV `1.89` CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)), tag-verified release automation ([`.github/workflows/release.yml`](.github/workflows/release.yml)), Dependabot + `deny.toml` supply-chain policy, Ubuntu validation preflight script with `veth` offload neutralization, and 8-tool State-of-the-Art comparison.
* **Upcoming milestones:**
  * `v0.2.0` (Phase 2): deterministic DES engine, `Host`/`Router`, L2/L3 codecs, `.toml` (`schema_version = 1`) scenario and `CommandLog` loader, seeded DST invariant tests, and `wirestep-cli` (`run`/`bench`, optional `--commands`) execution.
  * `v0.3.0` (Phase 3): L2 switch, finite `pfifo` tail-drop, UDP codec, streaming `.pcapng`/CSV exporters (`PcapNgSink` + `CsvSink`), expanded DST invariants, and congestion, fault-injection, and scalability validation scenarios (see [docs/sota_comparison.md](docs/sota_comparison.md)).
  * `v0.4.0` (Phase 4): interactive `wirestep-gui` canvas, logarithmic timeline, `CommandLog` rewind, header/table inspectors, and (conditional on schedule margin) Space-Time sequence chart.
  * `v1.0.0` (Phase 5): Linux `ip netns`/`tc`/`netem` and analytical $D/D/1/K$ cross-validation.

Track progress and versioning rules in **[CHANGELOG.md](CHANGELOG.md)**.

---

## Contributing

Contributions are welcome!

* Read **[CONTRIBUTING.md](CONTRIBUTING.md)** for the PR workflow, required CI checks, `wirestep-core` determinism rules, and SemVer/`schema_version` policies.
* Read **[ARCHITECTURE.md#4-in-tree-extension-recipes](ARCHITECTURE.md#4-in-tree-extension-recipes)** for planned Phase 2–3 in-tree blueprints to add protocols, queue disciplines, node timers, or trace exporters.

---

## License

Licensed under either of:

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `wirestep` by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
