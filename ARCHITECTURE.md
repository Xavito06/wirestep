# `wirestep` Architecture & Extension Guide

This document describes the 3-crate workspace layout, module dependency boundaries, core design invariants, and concrete *in-tree* recipes for extending `wirestep`.

---

## 1. High-Level Component Architecture

`wirestep` decouples the pure deterministic simulation library (`wirestep-core`) from its headless CLI (`wirestep-cli`) and native desktop UI (`wirestep-gui`). Both frontends talk only to the curated public facade exported by `wirestep-core/src/lib.rs`.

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
    CLI["wirestep-cli (headless)"]:::frontend
    GUI["wirestep-gui (eframe / egui)"]:::frontend
    CMD["CommandLog (.toml v1)"]:::input
    CORE["wirestep-core (DES · proto · node · inspect)"]:::core
    SINK(["TraceSink (streaming)"]):::sink
    PCAP["PcapSink (.pcap)"]:::output
    CSV["CsvSink (.csv)"]:::output
    NULL["NullSink (bench)"]:::output
    BUF["GuiFrameBuffer (GUI)"]:::output

    TOML -->|"run / bench"| CLI
    TOML -->|"Open / Reload"| GUI

    CLI -->|"Executes"| CORE
    CLI -.->|"--commands (optional)"| CMD
    GUI -->|"CutLink · Ping · Seek"| CMD
    GUI -.->|"NodeView / LinkView"| CORE
    CMD -->|"Re-simulates from t=0"| CORE

    CORE --> SINK
    SINK --> PCAP
    SINK --> CSV
    SINK --> NULL
    SINK --> BUF

    classDef input fill:#1E293B,stroke:#64748B,stroke-width:1.5px,color:#F1F5F9
    classDef frontend fill:#1E293B,stroke:#0891B2,stroke-width:1.5px,color:#F8FAFC
    classDef core fill:#7C2D12,stroke:#F97316,stroke-width:2.5px,color:#FFF7ED
    classDef sink fill:#164E63,stroke:#22D3EE,stroke-width:2px,color:#ECFEFF
    classDef output fill:#1E293B,stroke:#475569,stroke-width:1.5px,color:#E2E8F0
    linkStyle default stroke:#64748B,stroke-width:1.5px
```

---

## 2. Crate & Module Boundaries

| Path | Visibility / Role | Allowed External I/O Deps |
| :--- | :--- | :--- |
| `crates/wirestep-core/src/lib.rs` | Curated public API facade (`pub`); hides internal engine/node storage behind `pub(crate)`. | None directly |
| `crates/wirestep-core/src/proto/` | Stateless RFC binary codecs (`ethernet`, `arp`, `ipv4`, `icmp`, `udp`) and shared header tree decoder (`decode.rs`). | `thiserror` (`etherparse` only in `[dev-dependencies]`) |
| `crates/wirestep-core/src/des/` | Deterministic DES kernel: `ids.rs`, `clock.rs` (`SimTime(u64 ns)` + `(time_ns, seq)` + `NodeTimer`), `qdisc.rs`, `link.rs`, `command.rs`, `engine.rs`. | `serde`, `rand`, `rand_chacha` (**never** `toml`, `pcap-file`, `csv`) |
| `crates/wirestep-core/src/node/` | Network device state machines (`host`, `switch`, `router`, shared `arp_table`) behind uniform `Node::on_frame` / `Node::on_timer`. | `ipnet` (**never** `toml`, `pcap-file`, `csv`) |
| `crates/wirestep-core/src/inspect.rs` | Read-only snapshots (`NodeView`, `LinkView`) returned by `Engine::inspect_node` and `Engine::inspect_link`. | None |
| `crates/wirestep-core/src/trace.rs` | Streaming `TraceSink` trait, `#[non_exhaustive] pub enum TraceEvent` / `DropReason`, `NullSink`, `MultiSink`. | None |
| `crates/wirestep-core/src/scenario.rs` | **Leaf module:** versioned `.toml` (`schema_version = 1`, `deny_unknown_fields`) parser/validator for `ScenarioSpec` and `CommandLogFile`. | `serde`, `toml`, `ipnet`, `thiserror` |
| `crates/wirestep-core/src/export/` | **Leaf module:** $O(1)$-RAM streaming `PcapSink` (`pcap.rs`) and `CsvSink` (`csv.rs`). | `pcap-file`, `csv` |
| `crates/wirestep-cli/` | Headless `run` and `bench` binary. | `wirestep-core`, `clap` |
| `crates/wirestep-gui/` | Single-threaded native desktop app (4–6 ms/frame budget via `std::time::Instant`). | `wirestep-core`, `eframe`, `egui`, `egui_plot`, `rfd` |

---

## 3. Core Architectural Invariants

1. **Strict determinism in `wirestep-core`:** events are ordered in a min-heap by `(SimTime(u64 ns), seq: u64)`. Serialization time uses integer `u128` arithmetic:
   $$t_{\text{tx}} = \max\!\left(1,\; \left\lceil \frac{L \cdot 8 \cdot 10^9}{R} \right\rceil\right)\;\text{ns}$$
   Crate-local [`crates/wirestep-core/clippy.toml`](crates/wirestep-core/clippy.toml) mechanically forbids `HashMap`, `HashSet`, `Instant`, `SystemTime`, `ThreadRng`, `rand::thread_rng`, `rand::random`, and `SeedableRng::from_entropy` inside `wirestep-core` without blocking `std::time::Instant` in `wirestep-gui`.
2. **Leaf-module isolation:** `des/` and `node/` never import `toml`, `pcap-file`, or `csv`. Keeping serialization and capture formats confined to `scenario.rs` and `export/` guarantees that future Cargo feature flags (`default = ["toml", "pcap", "csv"]`) remain backwards-compatible in `v1.x`.
3. **Immutable topology + `CommandLog` deterministic rewind:** nodes and links live in `Vec<Node>` / `Vec<Link>` indexed by `NodeId` / `LinkId`. Seeking backwards to any $t_{\text{view}}$ replays the base `.toml` scenario and `CommandLog` entries with timestamp $\le t_{\text{view}}$ from $t=0$ — eliminating snapshot memory overhead while keeping GUI tables (`NodeView`/`LinkView`) 100% consistent with in-flight packets.
4. **Explicit transmission lifecycle & L2 storm protection:** links run `Enqueue -> TxStart -> TxComplete -> FrameArrive` without pre-scheduling queued arrivals on enqueue, allowing `CutLink` to flush queues cleanly. `Engine` enforces `max_sim_time_ns`, `max_events`, and `max_events_per_ms` hard limits, tripping `TraceEvent::CircuitBreakerTripped` on cyclic L2 broadcast storms without freezing the UI.
5. **Streaming $O(1)$ trace sinks:** `Engine` never retains an unbounded `Vec<TraceEvent>`. Exporters (`PcapSink`, `CsvSink`, `NullSink`) consume events on the fly, and `wirestep-gui` keeps only a bounded rolling frame window (`GuiFrameBuffer`, 4,096 frames).

---

## 4. *In-Tree* Extension Recipes

`wirestep` favors pragmatic *in-tree* modularity over dynamic trait-object plugin frameworks (`Box<dyn Node>` / `Any`), keeping compilation fast, borrow-checking ergonomic, and determinism auditable.

### Recipe 1: Adding a Binary Protocol Codec (`proto/`)

1. Create `crates/wirestep-core/src/proto/<protocol>.rs` with clean `encode(&self) -> Result<Vec<u8>, ProtoError>` and `decode(bytes: &[u8]) -> Result<Self, ProtoError>` methods (reusing `internet_checksum` from `proto/mod.rs` when applicable).
2. Add any new `EtherType` or IP protocol constants to `crates/wirestep-core/src/proto/mod.rs` and add new error variants to `#[non_exhaustive] pub enum ProtoError`.
3. Wire the new header layer into `crates/wirestep-core/src/proto/decode.rs` (`decode_frame(&[u8]) -> DecodedPacket`) so `wirestep-gui` and `wirestep-cli` automatically display the parsed fields without duplicating parsing logic.
4. Add roundtrip, checksum, and malformed-input tests in `crates/wirestep-core/tests/proto_oracle.rs`, cross-checking encoded bytes against `etherparse` (in `[dev-dependencies]`) and verifying captured `.pcap` output with `validation/verify_pcap.sh` (`tshark`).

### Recipe 2: Adding a Queue Discipline (`des/qdisc.rs`)

1. Implement the internal `QueueDiscipline` trait in `crates/wirestep-core/src/des/qdisc.rs`:
   * `enqueue(&mut self, frame: QueuedFrame) -> Result<(), QueuedFrame>`
   * `dequeue(&mut self) -> Option<QueuedFrame>`
   * `len(&self) -> usize`, `capacity(&self) -> Option<usize>`, `clear(&mut self)`
   (For example: byte-bounded `Bfifo`, RED, or strict priority queues.)
2. Keep all internal state deterministic (`VecDeque`, `BTreeMap`, seeded `ChaCha8Rng` if probabilistic dropping such as RED is needed — never `HashMap` or `thread_rng`).
3. Select the discipline from `LinkSpec` in `scenario.rs` (preserving default `Pfifo` compatibility for existing `schema_version = 1` files; bump `schema_version` only if breaking existing schemas). `des/link.rs`'s `Enqueue -> TxStart -> TxComplete -> FrameArrive` state machine requires no structural rewrite.
4. Add deterministic unit tests for enqueue, drop behavior, `len`, and `clear` in `crates/wirestep-core/tests/des_and_nodes.rs`.

### Recipe 3: Adding a Node Behavior or Protocol Timer (`node/`)

1. If the behavior requires scheduled timeouts or periodic sweeps, add a variant to `NodeTimerKind` in `crates/wirestep-core/src/node/mod.rs` rather than adding protocol-specific variants directly to `des::clock::EventKind` (the DES clock dispatches all node timers uniformly via `EventKind::NodeTimer { node, timer }`).
2. Implement frame handling and timer callbacks inside the target node (`host.rs`, `switch.rs`, `router.rs`, or a new `Node` enum variant) via the uniform `Node::on_frame` and `Node::on_timer` entry points. Remember: **never** import `toml`, `pcap-file`, or `csv` inside `node/`.
3. If the new state should be visible in `wirestep-gui`, expose a read-only projection in `crates/wirestep-core/src/inspect.rs` (`NodeView`) rather than making internal `Engine` or `Node` fields `pub`.
4. Add deterministic integration tests in `crates/wirestep-core/tests/des_and_nodes.rs` verifying identical event traces across repeated runs with the same seed.

### Recipe 4: Adding a Streaming Exporter (`export/`)

1. Create `crates/wirestep-core/src/export/<format>.rs` (leaf module) implementing `wirestep_core::trace::TraceSink::on_event(&mut self, event: &TraceEvent)`.
2. Write output incrementally ($O(1)$ RAM with respect to total simulated packets) and match `TraceEvent` with a wildcard arm (`_ => {}`) since `TraceEvent` is `#[non_exhaustive]`.
3. Re-export the sink cleanly from `crates/wirestep-core/src/export/mod.rs` and the curated facade in `crates/wirestep-core/src/lib.rs`.
4. Wire optional CLI flags in `crates/wirestep-cli/src/main.rs` (and `crates/wirestep-cli/tests/cli_contract.rs`) plus streaming roundtrip tests confirming deterministic byte output.
