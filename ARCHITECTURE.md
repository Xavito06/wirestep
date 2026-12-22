# `wirestep` Architecture & Extension Guide

`wirestep` is a deterministic, packet-level Discrete-Event Simulation (DES) network simulator currently at `v0.1.2` Phase 1 scaffolding (see [README.md](README.md) for overview and setup). This document describes the 3-crate Cargo workspace layout, crate and internal module dependency boundaries, core design invariants, and in-tree extension blueprints.

> **Implementation Status (`v0.1.2` — Phase 1 Scaffolding):** The repository currently implements the 3-crate workspace, crate-root `#![forbid(unsafe_code)]`, `wirestep_core::CORE_VERSION`, compile-time `rand`/`rand_chacha` OS-entropy exclusion plus crate-local Clippy determinism lints, `wirestep-cli` `.pcapng`-aligned contract stubs, and the non-blocking `wirestep-gui` desktop shell. Sections 1–4 document active `v0.1.2` boundaries and checks alongside the **target architecture** planned for Phases 2–4 (`v0.2.0`–`v0.4.0`), with Phase 5 (`v1.0.0`) Linux and analytical cross-validation noted where referenced (see [README.md#project-status](README.md#project-status)).

---

## 1. High-Level Target Component Architecture

`wirestep` decouples its deterministic simulation library (`wirestep-core`) from its headless CLI (`wirestep-cli`) and native desktop UI (`wirestep-gui`). `crates/wirestep-core/src/lib.rs` exposes a curated `pub` facade while keeping internal engine and device storage `pub(crate)`. In Phases 2–3, this facade will expose `Engine` construction from a loaded configuration, borrowed `&mut dyn TraceSink` / `MultiSink` event streaming, horizon/time stepping, `CommandLog` interventions and rewind, and read-only `inspect_node` / `inspect_link` snapshots.

```mermaid
---
config:
  flowchart:
    curve: basis
    nodeSpacing: 45
    rankSpacing: 52
---
flowchart TD
    TOML["Scenario (.toml v1)"]:::input
    CMDFILE["CommandLogFile (.toml v1)"]:::input
    CLI["wirestep-cli (headless)"]:::frontend
    GUI["wirestep-gui (eframe / egui)"]:::frontend
    CORE["wirestep-core (Engine · CommandLog · DES · proto · node)"]:::core
    SINK(["TraceSink / MultiSink"]):::sink
    PCAPNG["PcapNgSink (.pcapng)"]:::output
    CSV["CsvSink (CSV dir)"]:::output
    NULL["NullSink (bench)"]:::output
    BUF["GuiFrameBuffer (wirestep-gui TraceSink)"]:::output

    TOML -->|"run / bench"| CLI
    CMDFILE -.->|"--commands (optional)"| CLI
    TOML -->|"Open / Reload"| GUI
    CMDFILE <-.->|"Import / export"| GUI

    CLI -->|"Load & run"| CORE
    GUI -->|"Load · Step · Seek · CutLink · InjectPing"| CORE
    CORE -.->|"NodeView / LinkView"| GUI

    CORE --> SINK
    SINK --> PCAPNG
    SINK --> CSV
    SINK --> NULL
    SINK --> BUF
    BUF -.->|"Reads rolling window"| GUI

    classDef input fill:#1E293B,stroke:#64748B,stroke-width:1.5px,color:#F1F5F9
    classDef frontend fill:#1E293B,stroke:#0891B2,stroke-width:1.5px,color:#F8FAFC
    classDef core fill:#7C2D12,stroke:#F97316,stroke-width:2.5px,color:#FFF7ED
    classDef sink fill:#164E63,stroke:#22D3EE,stroke-width:2px,color:#ECFEFF
    classDef output fill:#1E293B,stroke:#475569,stroke-width:1.5px,color:#E2E8F0
    linkStyle default stroke:#64748B,stroke-width:1.5px
```

*Edge semantics (target architecture): solid arrows denote primary execution or streaming data flow; dashed arrows denote optional file I/O, read-only state projections, or reads from bounded UI buffers. `PcapNgSink`, `CsvSink`, and `NullSink` will live in `wirestep-core`; `GuiFrameBuffer` will implement `TraceSink` in `wirestep-gui`.*

---

## 2. Crate & Module Boundaries

| Path | Status | Visibility / Role | Allowed Crate Dependencies |
| :--- | :--- | :--- | :--- |
| `crates/wirestep-core/src/lib.rs` | `v0.1.2` (`CORE_VERSION`) · Phase 2 facade | Public API facade (`pub`); hides internal engine and node storage behind `pub(crate)` and keeps `toml`/`ipnet` out of public types. | None (re-exports public API items from internal submodules) |
| `crates/wirestep-core/src/ids.rs` | Planned (Phase 2) | Root newtype identifiers (`SimTime(u64)`, `NodeId`, `LinkId`, `LinkDir`, `PortRef`, `FrameId`, `DatagramId`, `FlowId`) with zero sibling imports. | None |
| `crates/wirestep-core/src/proto/` | Planned (Phase 2; UDP in Phase 3) | Stateless binary codecs (`ethernet`, `arp`, `ipv4`, `icmp`, `udp`), reference-counted immutable `FrameBytes(Arc<[u8]>)` buffers, and tolerant header decoder (`decode.rs`). | `thiserror` (`etherparse` only in `[dev-dependencies]`) |
| `crates/wirestep-core/src/des/` | Planned (Phase 2) | Deterministic DES kernel: `config.rs` (`Arc<SimConfig>`, rounded integer `loss_ppm: u32`), `clock.rs` (`(SimTime, EventClass, seq: u64)` min-heap without commands + `EventKind::NodeTimer`), `qdisc.rs` (finite `Pfifo` from Phase 2), `link.rs` (Sans-I/O `EnqueueOutcome`, per-`(seed, link_id, dir)` `ChaCha8Rng`, `epoch` incremented only on `CutLink`, clears `tx_busy`), `command.rs` (in-memory `CommandLog` + `#[non_exhaustive]` `SimCommand`, no `serde`), `engine.rs` (`Send + 'static`, command cursor merge outside heap, `Engine::from_config` rewind rebuild, `mem::take` `action_buf`). | `rand`, `rand_chacha` (**never** `toml`, `pcap-file`, `csv`, `ipnet`, `serde`) |
| `crates/wirestep-core/src/node/` | Planned (Phase 2; Switch in Phase 3) | Closed `Node` enum (`host` with `enum App`, `switch` filtering multicast/zero src MAC, `router` with L2 filter, `iface_up` check & RFC 1812 order, reusable `arp_table` helper with lazy expiration, RFC 826 passive learning & table-monotonic `next_gen: u64`) with `Node::on_frame` / `on_timer` / `on_traffic` / `on_command` / `on_link_state` writing into a reusable `out: &mut Vec<NodeAction>`, `NodeTimerKind` (including `App { app, gen }`), node config types. | `ipnet` (**never** `toml`, `pcap-file`, `csv`) |
| `crates/wirestep-core/src/inspect.rs` | Planned (Phase 2) | Read-only snapshots (`TopologyView`, `NodeView` with `(Ipv4Addr, u8)` routes and `pending_arp_len`, `LinkView` with `queue_len`/`in_flight`/`tx_busy`) returned by `Engine::topology`, `inspect_node`, and `inspect_link`. | None |
| `crates/wirestep-core/src/trace.rs` | Planned (Phase 2) | Streaming `TraceSink` trait (+ `impl TraceSink for &mut T`), `#[non_exhaustive]` `TraceEvent` (`Debug + Clone + PartialEq + Eq`, including `FrameEnqueued`, `FrameTxStart { .., queue_len }`, `NodeDrop { frame_id: Option<FrameId>, .. }`, `LinkStateChanged`, `FlowRegistered`, `DatagramGenerated`, `DatagramDelivered`, `PingTimeout`, `PingUnreachable`) and `DropReason`, `NullSink`, and `MultiSink`. | None |
| `crates/wirestep-core/src/scenario.rs` | Planned (Phase 2) | **Boundary adapter:** parser/validator (`#[non_exhaustive]` `ScenarioError` without leaking `toml::de::Error`) for flat-struct `.toml` `ScenarioSpec` (yielding opaque `Scenario(Arc<SimConfig>)`) and `CommandLogFile` (`parse_command_log` in Phase 2; `command_log_to_toml_string` in Phase 4) with `schema_version = 1`, `deny_unknown_fields`, TOML integers `<= i64::MAX`, finite `loss_rate`/`pos`, rounded `loss_ppm`, `1 <= queue_packets <= 65_536`, `arp_ttl_ns`/`mac_aging_ns` > 0, unicast MAC/IP + `Host.gateway` + no self-loops/duplicate port bindings, and strict CIDR/route validation. | `serde`, `toml`, `ipnet`, `thiserror` |
| `crates/wirestep-core/src/export/` | Planned (Phase 3) | **Boundary adapter:** streaming `PcapNgSink` (`pcapng_sink.rs`, $O(1)$ RAM, explicit `Endianness::Little`, all IDBs before first EPB with mandatory `IfTsResol(9)`, `IfName` as `<node_id>:<iface_name>`, `Flags` `0b01`/`0b10`, causal `Comment` with `fid`/`parent`/`dg`/`qlen`/`qwait_us` on TX and `fid`/`dg` on RX, `IsbOsDrop(0)` + `IsbIfDrop` for qdisc drops) and `CsvSink` (`csv_sink.rs`, streaming $O(1)$ `queue_series.csv` plus $O(N_{\text{datagrams}})$ per-datagram state flushed at close into `packets.csv` and `summary.csv` with exact nearest-rank `p95`); re-exported via `export/mod.rs` as `pub use export::{CsvSink, PcapNgSink}`. | `pcap-file`, `csv` |
| `crates/wirestep-cli/` | `v0.1.2` contract stubs · Phase 2 execution · Phase 3 export | Headless `run` (Phase 2 execution; Phase 3 `.pcapng`/CSV export via `--pcap-out`, optional `--pcap-iface`, and `--csv-dir`) and `bench` (Phase 2 throughput benchmark with `NullSink`, `--repeats >= 1` via `NonZeroUsize`) binary. In `v0.1.2`, `--help`/`--version` (bound to `CORE_VERSION`) exit `0`; valid `run <SCENARIO>` and `bench <SCENARIO>` print a Phase 2 stub notice and exit `2` (verified by an inline `clap` schema check and [`cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs)). | `wirestep-core`, `clap` |
| `crates/wirestep-gui/` | `v0.1.2` shell · Phase 4 UI | Single-threaded native desktop app. In `v0.1.2`, embeds `assets/brand/wirestep-mark-dark-256.png`, hides the Windows console window in `--release` builds, locks dark theme (`egui::Theme::Dark` + OS window chrome), renders a non-blocking `.toml` picker, empty plot, reactive idle sleep (0 % continuous repaint), and frame timer, and includes 8 headless unit tests. Phase 4 adds canvas, packet/table inspectors, `GuiFrameBuffer` (4,096 frames), `QueueHistoryBuffer` (2,048 samples/port with online power-of-2 min-max compaction), a target 4–6 ms `Play` budget and 6–8 ms/frame single-threaded shadow-`Engine` time-sliced seek (`run_until_budget`), and (conditional on Phase 4 schedule margin) a Space-Time chart (`space_time.rs`) fed solely by `GuiFrameBuffer`. | `wirestep-core`, `eframe`, `egui`, `egui_plot`, `rfd` |

### Internal Module Layering (Target `wirestep-core`)
The internal dependency graph is acyclic at the submodule level:
* **Base primitives (`ids.rs`, `proto/`):** zero imports from sibling simulation modules.
* **Trace contract (`trace.rs`):** depends only on `ids.rs` and `proto::FrameBytes`.
* **Device layer (`node/`):** depends only on `ids.rs`, `proto/`, and `trace.rs`; appends `NodeAction` effects into a reusable `out: &mut Vec<NodeAction>` buffer so `node/` never imports `des/`.
* **Kernel layer (`des/config.rs`, `des/clock.rs`, `des/qdisc.rs`, `des/link.rs`, `des/command.rs`, `des/engine.rs`):** depends on `ids.rs`, `proto/`, `trace.rs`, and `node/`. `des/clock.rs` dispatches `EventKind::NodeTimer` without coupling to protocol internals, `des/config.rs` composes `node/` config structs (keeping `ipnet` and `serde` out of `des/`), and `des/engine.rs` merges `CommandLog` from a cursor outside the event heap.
* **Projection & I/O adapters (`inspect.rs`, `scenario.rs`, `export/`):** sit at the crate boundary with **inward-only** dependencies (`inspect.rs -> ids.rs, des/, node/`; `export/ -> ids.rs, trace.rs`; `scenario.rs -> ids.rs, des/, node/`). `scenario.rs` translates `.toml` specs into opaque `Scenario(Arc<SimConfig>)` so `des/` never imports `scenario.rs` or `serde`.

### Workspace-Wide Constraints (Enforced in `v0.1.2`)
* `#![forbid(unsafe_code)]` is enabled on the crate roots (`src/lib.rs`, `src/main.rs`) of all three crates (`wirestep-core`, `wirestep-cli`, `wirestep-gui`).
* Root `Cargo.toml` sets `resolver = "2"`, `edition = "2021"`, declares `rust-version = "1.89"`, disables `default-features` on `rand` and `rand_chacha` (excluding `getrandom` and OS-entropy RNGs from `wirestep-core` across all targets), locks minor series `eframe`/`egui`/`egui_plot = "0.29"` and `rfd = "0.15"` (resolved versions recorded in `Cargo.lock`), and declares pure-Rust `pcap-file` for Phase 3 capture (zero native `libpcap`).
* [`crates/wirestep-core/tests/workspace_deps_smoke.rs`](crates/wirestep-core/tests/workspace_deps_smoke.rs) runs in `cargo test --workspace --locked` and contains 8 tests verifying: (1) `crates/wirestep-core/Cargo.toml` excludes `clap`, `eframe`, `egui`, `egui_plot`, `rfd`, `etherparse`, and `getrandom` from `[dependencies]` while keeping `etherparse` in `[dev-dependencies]`, and `crates/wirestep-cli/Cargo.toml` excludes GUI crates; (2) `rand`/`rand_chacha` disable OS-entropy features and `cargo tree -p wirestep-core --target all` contains zero `getrandom`; (3) all 15 disallowed entries in [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml) and the absence of any workspace-root `clippy.toml`/`.clippy.toml`; (4) automated source scanning ensuring non-boundary modules under `crates/wirestep-core/src/` never reference `toml`, `pcap_file`, or `csv` and that `ids.rs`/`des/`/`proto/` never reference `ipnet`; (5) `wirestep_core::CORE_VERSION` matching `[workspace.package].version` in root `Cargo.toml`; plus three dependency smoke tests (`etherparse`, `pcap-file`, and `ipnet`/`ChaCha8Rng`).
* [`crates/wirestep-cli/tests/cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs) (8 integration tests) and `crates/wirestep-cli/src/main.rs` (`verify_cli_definition` via `Cli::command().debug_assert()`) verify the CLI contract stubs, while `crates/wirestep-gui/src/main.rs` includes 8 headless unit tests validating `std::time::Instant`, icon decoding, dark-theme lock, non-blocking background file dialog polling, and zero continuous repaints while idle.

---

## 3. Core Architectural Invariants

Invariant 1's compile-time feature exclusion and Clippy guard are enforced in `v0.1.2` via `cargo clippy --workspace --all-targets --locked -- -D warnings` and `workspace_deps_smoke.rs` in CI; the runtime mechanics below govern the target Phases 2–4 implementation.

1. **Strict determinism in `wirestep-core`:** events are ordered in a min-heap by `(SimTime(u64), EventClass, seq: u64)` with explicit discriminants `#[repr(u8)] enum EventClass { TxComplete = 0, FrameArrive = 1, TrafficTick = 2, NodeTimer = 3, ApplyCommand = 4 }` and manual `Ord`/`PartialEq` on that tuple—ensuring $D/D/1/K$ departures before arrivals, `ArpReply` before `ArpTimeout`, and exact live-vs-replay equivalence. User commands (`CommandLog`) do **not** enter the heap (so they never consume `seq`): `Engine` merges the heap head with `(next_cmd.time, EventClass::ApplyCommand)` via `cmd_cursor`, `run_until(t, sink)` advances `engine.now()` to `t`, and `inject(cmd, sink)` appends `(self.now(), cmd)` (truncating `> self.now()`) and immediately drains `run_until(self.now(), sink)` so live and replay states match bit-for-bit even for zero-delay events (`TrafficTick`). Serialization time uses integer `u128` arithmetic:
   $$t_{\text{tx}} = \max\!\left(1,\; \left\lceil \frac{L \cdot 8 \cdot 10^9}{R} \right\rceil\right)\;\text{ns}$$
   where $L$ is the Ethernet L2 frame length in bytes (with 60 B IEEE 802.3 minimum padding, excluding L1 preamble/SFD/IFG and the 4 B L2 FCS; IPv4 MTU = 1500 B → max 1514 B L2 frame) and $R > 0$ is the link bit rate in bits/s (validated at scenario load time). Link packet loss uses a dedicated `rand_chacha::ChaCha8Rng` stream per `(seed, link_id, dir)` (derived deterministically from the scenario/CLI `--seed`) and rounded integer `loss_ppm: u32` thresholds via `next_u32()` (short-circuited when `loss_ppm == 0`, no `f64` or `rand` distribution APIs in drop decisions), so adding traffic on one flow never shifts unrelated links' loss outcomes and re-seeds identically on replay from $t=0$. Root `Cargo.toml` disables `default-features` on `rand`/`rand_chacha`, and crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml) restricts 15 paths (`std::collections::HashMap`, `std::collections::HashSet`, `std::hash::RandomState`, `std::time::Instant`, `std::time::SystemTime`, `std::env::var`, `rand::rngs::ThreadRng`, `rand::rngs::OsRng`, `rand_core::OsRng`, `rand::thread_rng`, `rand::random`, `rand::SeedableRng::from_entropy`, `rand_core::SeedableRng::from_entropy`, `rand::Rng::gen_bool`, and `rand::Rng::gen_range`) inside `wirestep-core`. Never place a `clippy.toml` or `.clippy.toml` at the workspace root so `wirestep-gui` retains `std::time::Instant`.
2. **Boundary-module confinement for format I/O:** non-boundary modules (`proto/`, `des/`, `node/`, `inspect.rs`, `trace.rs`) never import `toml`, `pcap-file`, or `csv` (`des/command.rs` may derive `serde` traits without importing TOML), enforced automatically by `non_boundary_core_modules_never_import_format_io_crates` in `workspace_deps_smoke.rs`. Keeping TOML parsing and capture/CSV formats confined to `scenario.rs` and `export/` preserves the option to gate them behind Cargo feature flags in future releases.
3. **Fixed topology membership + `CommandLog` deterministic rewind:** topology membership is immutable after load—nodes and links live in `Vec<Node>` / `Vec<Link>` with stable `NodeId` / `LinkId` indices—while runtime operational state (such as a link taken down by `CutLink` or restored by `RestoreLink`) mutates during execution. `CommandLog` (`des/command.rs`) is an in-memory ordered sequence of timestamped interventions (`CutLink`, `RestoreLink`, `InjectPing`, `InjectTraceroute`, `StartUdp`, per FR8 in [`docs/sota_comparison.md`](docs/sota_comparison.md#31-functional-requirements-fr1fr8)), serialized to and loaded from `.toml` via `CommandLogFile` in `scenario.rs`. `Engine` retains the immutable `des/config.rs` initial configuration in memory without re-parsing `.toml`. Seeking backwards to $t_{\text{view}}$ reconstructs a fresh `Engine::from_config` (avoiding stale fields across `seq`, `FrameId`/`DatagramId`, per-link RNGs, `ArpTable`, MAC tables, and `App` state) and replays `CommandLog` entries inclusively up to `time <= t_view` (retaining later entries for forward replay, or truncating entries `> t_view` when a new edit branches the timeline). During interactive rewind, `wirestep-gui` clears `GuiFrameBuffer` before replay so it repopulates with the trailing 4,096 frames up to $t_{\text{view}}$, and `NodeView`/`LinkView` reflect the full replayed state at $t_{\text{view}}$. File-writing sinks (`PcapNgSink`, `CsvSink`) attach only to forward single-pass runs (batch CLI execution or on-demand GUI `.pcapng` export per FR8), never across interactive rewind.
4. **Explicit transmission lifecycle:** each `Link` in `Vec<Link>` is full-duplex (two independent directional queues and transmitters per `LinkId`, addressed via `PortRef { link, dir }`) and runs Sans-I/O (`Link::enqueue -> EnqueueOutcome`). Frames progress through four DES stages: `Enqueue` (minting a fresh per-hop `FrameId`, emitting `TraceEvent::FrameEnqueued`, stamping `enqueue_time_ns`, admitting into queue or dropping via `Pfifo` tail-drop) -> synchronous `TxStart` (not a heap event; begins serialization, increments `in_flight`, records `queue_wait_ns = now - enqueue_time_ns`) -> `TxComplete` (after $t_{\text{tx}}$) -> `FrameArrive` (after propagation delay $d_{\text{prop}}$, always decrementing `in_flight`). Because queued frames do not pre-schedule arrival events on enqueue, `CutLink` clears `tx_busy = false` on both ends, flushes queued frames emitting `FrameDropped(LinkDown)`, increments `link.epoch` (only on `CutLink`), and `Engine` invokes `Node::on_link_state(iface, false)` so nodes flush port-scoped ARP/MAC entries and `Router` detects `iface_up == false` before emitting `Transmit` (generating `ICMP Network Unreachable` code 0); frames already in flight are dropped on completion or arrival by validating `link.epoch`.
5. **Simulation horizon & L2 storm protection:** `Engine` enforces a simulation time horizon (`max_sim_time_ns`, terminating normally without emitting `TraceEvent::CircuitBreakerTripped`) and storm-protection limits (`max_events` total and `max_events_per_ms` per $O(1)$ tumbling **simulated** millisecond bucket `now.0 / 1_000_000`, since `Instant` is disallowed in `wirestep-core`), configured from scenario settings with engine defaults. Exceeding event limits latches `halted = true`, halts execution, and emits `TraceEvent::CircuitBreakerTripped`, preventing simulated-time livelock on cyclic L2 broadcast storms in both CLI and GUI runs (while GUI render-loop responsiveness is handled separately by `wirestep-gui`'s Phase 4 target 4–6 ms `Play` / 6–8 ms shadow-`Engine` time-sliced seek budgets).
6. **Streaming trace sinks & DST invariant auditing:** `Engine` (verified `Send + 'static`) never retains an unbounded `Vec<TraceEvent>`. `PcapNgSink` and `NullSink` run in strict $O(1)$ RAM (`CsvSink` streams `queue_series.csv` in $O(1)$ RAM and retains $O(N_{\text{datagrams}})$ per-datagram state flushed at close into `packets.csv` and `summary.csv` with exact nearest-rank `p95`), and `wirestep-gui` keeps bounded rolling/compacted buffers (`GuiFrameBuffer` of 4,096 frames and `QueueHistoryBuffer` of 2,048 samples/port via online power-of-2 min-max compaction). Starting in Phase 2 (`seed in 0..20` over host/router topologies, expanded in Phase 3 to `seed in 0..100` with loop-free L2 trees and UDP), `crates/wirestep-core/tests/dst_invariants.rs` audits two separate exact conservation invariants—per-link (`FrameEnqueued == FrameDropped + FrameArrive + LinkView.queue_len + LinkView.in_flight`) and per-node delivery accounting (every `FrameArrive` resolves to forwarded `parent == Some(fid)`/`pending_arp`, local consumption, or `NodeDrop(frame_id: Some(fid))`, with pre-enqueue `NodeDrop(frame_id: None)` audited by `DatagramId`)—plus queue bounds, link `epoch` safety, `etherparse` wire + `calc_*` checksum validity, and `RecordingSink(Vec<TraceEvent>)` `assert_eq!` idempotence for split-stepping (`run_until(T)` vs. `run_until(T/2); run_until(T)`) and live-command vs. replay runs.

---

## 4. In-Tree Extension Recipes

> **Target Blueprints (Phases 2–3):** These recipes describe the extension points introduced as Phases 2–3 land `proto/`, `des/`, `node/`, and `export/` in `wirestep-core`.

For device and queue-discipline extensibility, `wirestep` targets static enum dispatch (`Node`, `Qdisc`) and in-tree modules rather than dynamic plugin frameworks (`Box<dyn Node>` / `Any`), avoiding runtime downcasting and keeping all node implementations inside `wirestep-core` under `crates/wirestep-core/clippy.toml` determinism checks.

### Recipe 1: Adding a Binary Protocol Codec (`proto/`)

1. Create `crates/wirestep-core/src/proto/<protocol>.rs` with `encode(&self) -> Result<Vec<u8>, ProtoError>` and `decode(bytes: &[u8]) -> Result<Self, ProtoError>` methods (reusing `internet_checksum` from `proto/mod.rs` when applicable). Register the module in `crates/wirestep-core/src/proto/mod.rs` and re-export any public types from `crates/wirestep-core/src/lib.rs`.
2. Add any new `EtherType` or IP protocol constants to `crates/wirestep-core/src/proto/mod.rs` and add error variants to `#[non_exhaustive] pub enum ProtoError`.
3. Register the new header layer in `crates/wirestep-core/src/proto/decode.rs` (`decode_frame(&[u8]) -> DecodedPacket`). Because `DecodedPacket` represents parsed headers as a generic layer/field tree, the Phase 4 `wirestep-gui` packet inspector will render new layers without protocol-specific frontend parsing branches.
4. Add roundtrip, checksum, and malformed-input tests in `crates/wirestep-core/tests/proto_oracle.rs`, cross-checking encoded bytes against `etherparse` (in `[dev-dependencies]`), and verify captured `.pcapng` output with `validation/verify_pcap.sh` (`tshark`, planned for Phase 5).

### Recipe 2: Adding a Queue Discipline (`des/qdisc.rs`)

1. Implement the internal (`pub(crate)`) `QueueDiscipline` trait in `crates/wirestep-core/src/des/qdisc.rs`:
   * `enqueue(&mut self, frame: QueuedFrame, now: SimTime) -> Result<(), (QueuedFrame, DropReason)>` (returns the dropped frame and `DropReason`—e.g., tail-drop vs. early drop—so `des/link.rs` emits a drop `TraceEvent` with that `DropReason`; `QueuedFrame` carries both frame byte length and `enqueue_time_ns: SimTime` so future byte-bounded disciplines like `Bfifo` or sojourn-time AQM like `CoDel` fit without signature changes)
   * `dequeue(&mut self, now: SimTime) -> Option<QueuedFrame>`
   * `len(&self) -> usize`, `capacity(&self) -> Option<usize>` (queued frame count and optional frame cap), `clear(&mut self)`
2. Keep all internal state deterministic (`VecDeque`, `BTreeMap`, complying with Invariant 1 and [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml)). If probabilistic dropping (such as RED) is needed, derive a deterministic sub-seed from `Engine`'s seeded `ChaCha8Rng` at link construction and store a seeded `ChaCha8Rng` inside the qdisc struct so `enqueue` keeps its signature and $t=0$ replay re-seeds identically.
3. Add the discipline variant to `crates/wirestep-core/src/des/config.rs`, map `LinkSpec` into it inside `scenario.rs` (preserving default `Pfifo` compatibility for `schema_version = 1` and keeping `scenario.rs -> des/` inward-only; bump `schema_version` only on breaking schema changes), and dispatch via a closed `enum Qdisc` inside `des/link.rs`.
4. Add direct unit tests for `enqueue`, drop behavior, `len`, and `clear` in a `#[cfg(test)] mod tests` block inside `crates/wirestep-core/src/des/qdisc.rs` (external `tests/*.rs` cannot import `pub(crate)` traits), and add end-to-end link/queue integration tests through the public facade in `crates/wirestep-core/tests/des_and_nodes.rs`.

### Recipe 3: Adding a Node Behavior or Protocol Timer (`node/`)

1. If the behavior requires scheduled timeouts or periodic sweeps, add a variant to `NodeTimerKind` in `crates/wirestep-core/src/node/mod.rs` rather than adding protocol-specific variants directly to `des/clock.rs` (`EventKind::NodeTimer { node, timer }` dispatches all node timers uniformly). Prefer lazy expiration on lookup for table TTLs/aging and include a generation counter (`gen: u64`) on cancelable per-entry timers (such as `ArpTimeout`) so stale timers are ignored cheaply.
2. Implement frame, timer, and traffic/command callbacks inside the target node (`host.rs`, `switch.rs`, `router.rs`, or a new `Node` enum variant) via `Node::on_frame`, `Node::on_timer`, and `Node::on_command`, appending `NodeAction` effects into a reusable `out: &mut Vec<NodeAction>` buffer for `des/engine.rs` to execute (avoiding per-event heap allocations while keeping `node/` decoupled from `des/engine.rs`). Do not import `toml`, `pcap-file`, or `csv` inside `node/` (Invariant 2). Adding a new `Node` enum variant also requires updating the node config type composed by `des/config.rs`, mapping it from `ScenarioSpec` in `scenario.rs`, instantiating it in `des/engine.rs`, and updating exhaustive projections in `inspect.rs`.
3. Expose GUI-visible state as read-only projections in `crates/wirestep-core/src/inspect.rs` (`NodeView`) rather than making internal `Engine` or `Node` fields `pub`.
4. Add deterministic integration tests in `crates/wirestep-core/tests/des_and_nodes.rs` verifying identical event traces across repeated runs with the same seed.

### Recipe 4: Adding a Streaming Exporter (`export/`)

1. Create `crates/wirestep-core/src/export/<format>.rs` (boundary adapter) implementing `crate::trace::TraceSink::on_event(&mut self, event: &TraceEvent)`. Because `Engine` borrows `&mut dyn TraceSink` per step/run (and `MultiSink` borrows inner `&mut dyn TraceSink` targets), callers retain ownership of concrete exporters. Latch the first mid-stream I/O error internally during infallible `on_event` calls and return it from an inherent finalization method (`finish`/`flush -> Result<_, _>`) at end of run.
2. Write output incrementally ($O(1)$ RAM with respect to total simulated packets) and match `TraceEvent` with a wildcard arm (`_ => {}`) since `TraceEvent` is `#[non_exhaustive]`.
3. Re-export the sink from `crates/wirestep-core/src/export/mod.rs` and `crates/wirestep-core/src/lib.rs` (composable alongside other sinks via `MultiSink`).
4. Add optional CLI flags in `crates/wirestep-cli/src/main.rs`, update CLI contract tests in [`crates/wirestep-cli/tests/cli_contract.rs`](crates/wirestep-cli/tests/cli_contract.rs) (currently asserting Phase 1 stub behavior), and add streaming roundtrip tests confirming deterministic byte output in `crates/wirestep-core/tests/exporters.rs`.
