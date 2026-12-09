# State-of-the-Art Comparison & Requirements (`wirestep`)

This document compares **`wirestep`** against seven established network simulation and emulation tools across licensing, resource footprint, deterministic discrete-event modeling, version-control ergonomics, operating-system requirements, and classroom/lab suitability, and summarizes the functional and non-functional requirements of the `wirestep` MVP.

---

## 1. Comparative Matrix of Reference Tools

Seven reference tools spanning the main paradigms in networking education and research [1], [2] **Cisco Packet Tracer**, **GNS3**, **Mininet**, **`ns-3`**, **Filius**, **Kathará**, and **CORE** are evaluated alongside the **`wirestep` (MVP target)**.

| Tool | License | Footprint (Install / RAM) | DES Determinism & Finite Queues | Scenario Format (Git) | OS / Privilege Requirements | Educational & Lab Suitability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Cisco Packet Tracer** [1], [3], [4] | Proprietary closed-source (free only with a NetAcad / Skills for All account) | Medium-high: ~1.4 GB disk; ≥ 4 GB RAM recommended (> 2 GB spikes on large topologies) | Closed internal event simulation; non-auditable queues and timers with no verifiable $D/D/1/K$ model | Proprietary binary `.pkt` / `.pka`; unsuitable for Git diffs or code review | Windows, macOS, and Ubuntu (64-bit); no `root`, but requires periodic NetAcad login | Widely adopted for introductory networking and CCNA labs, but closed-source, Cisco-CLI centric, and lacks verifiable `.pcap` export and quantitative queue metrics |
| **GNS3** [1], [5], [6] | GNU GPLv3 *(vendor router/switch OS images require separate commercial licenses)* | High: ≥ 1 GB base + device images (35 GB+ SSD rec.); 4 GB RAM min., 16 GB+ rec. for multi-router labs | Real-time emulation (QEMU/Dynamips/Docker); no deterministic DES clock or state rewind | JSON `.gns3` and `.gns3project` archives (binary OS images excluded from Git) | Windows, macOS, and Linux; requires hardware virtualization (VT-x/AMD-V) and typically the GNS3 VM | Strong for advanced labs using real vendor firmware, but heavy in RAM and setup overhead for introductory L2/L3 courses or analytical queueing experiments |
| **Mininet** [1], [7], [8] | BSD 3-Clause | Low per node (processes in namespaces sharing the host kernel), but requires a full Linux VM on Windows/macOS | Real-time Linux kernel emulation (`tc` / `netem` / OVS); subject to OS CPU scheduling, no DES clock or rewind | Python scripts (Git-friendly) | Native Linux (or Linux VM); requires `root` / `CAP_NET_ADMIN` privileges | Excellent for SDN/OpenFlow and scriptable Linux labs, but lacks an interactive GUI for step-by-step header and table inspection |
| **`ns-3`** [1], [2], [9], [10] | GNU GPLv2 | High build footprint: `ns-allinone` tree + C++17/CMake toolchain (multiple GB on disk; ≥ 4 GB RAM) | High-precision deterministic DES engine; configurable finite queues (`DropTail`, AQM) and native `.pcap` export | C++ or Python source code (Git-friendly) | Native Linux/macOS; Windows only via WSL2 or VM; no `root` needed in simulation mode | Gold standard for research and quantitative modeling, but steep C++ learning curve and no real-time interactive GUI (*NetAnim* is an offline post-run viewer) |
| **Filius** [11], [12] | GNU GPLv2 / GPLv3 | Lightweight: cross-platform Java app (~tens of MB + JRE 17+ or bundled runtime) | Simplified didactic animation model; no configurable finite queues (`pfifo`/tail-drop), no quantitative $t_{\text{tx}}$ timing, and no `.pcap` export | `.fls` file (compressed ZIP archive; poorly suited for `git diff`) | Windows, Linux, and macOS (Java); no elevated privileges | Very approachable for introductory networking concepts, but lacks quantitative queueing fidelity and Wireshark/`.pcap` interoperability for engineering courses |
| **Kathará** [1], [13], [14] | GNU GPLv3 | Low-medium per container (shared kernel), plus Docker engine and Linux/FRR image overhead | Real-time container emulation (Docker/Kubernetes); no deterministic DES logical clock or rewind | Plain-text directory (`lab.conf` + `.startup` scripts; Git-friendly) | Linux, Windows, and macOS with a running Docker daemon (WSL2/VM on Windows and macOS) | Very solid for university routing labs (BGP/OSPF/FRR) and security exercises, but CLI-driven without packet-level timeline animation or step-by-step visual inspection |
| **CORE** [1], [15], [16] | BSD 2-Clause | Low-medium per node (lightweight Linux containers) on top of a Linux host environment | Real-time emulation (`ip netns`, bridges, `tc`/`netem`); no deterministic DES engine or internal state rewind | XML files (and legacy `.imn`; Git-friendly) | Linux (kernel ≥ 3.3, `iproute2`, `nftables`/`iptables`, Python 3.10+, Tcl/Tk) with `root` (`core-daemon`) | Practical for real-time visual prototyping on real Linux stacks, but tied to privileged Linux hosts and lacks microsecond/millisecond deterministic time control |
| **`wirestep` (MVP target)** | Dual `MIT OR Apache-2.0` | Very low: native Rust binaries (`wirestep-cli` / `wirestep-gui`), zero `libpcap` or VMs; $O(1)$ streaming RAM in CLI | Deterministic DES engine (`SimTime(u64 ns)`, `(time_ns, seq)`, `ChaCha8Rng`); integer `u128` $t_{\text{tx}}$, $d_{\text{prop}}$, and finite `pfifo` (*tail-drop*) queues validated against $D/D/1/K$ and Linux | Versioned plain-text `.toml` (`schema_version = 1`) for scenarios and `CommandLog` (100% Git-friendly) | Native Windows and Linux binaries with zero OS privileges or login *(Linux VM used only for external validation)* | Purpose-built for L2/L3 architecture and congestion labs: native GUI with logarithmic time scale, deterministic rewind, live MAC/ARP/LPM tables, queue plots, and Wireshark-verified `.pcap` |

---

## 2. Operational Gap Analysis

Classifying existing platforms along the simulation-versus-emulation spectrum [1] shows that no single tool simultaneously provides interactive visual inspection, quantitative discrete-event determinism, and privilege-free portability for L2/L3 networking labs:

* **Proprietary closed simulators (Cisco Packet Tracer):** although effective for introductory visual pedagogy [3], [4], they impose closed licensing with mandatory account sign-in, binary `.pkt` files incompatible with Git workflows, and opaque internal queue and timer behavior that cannot be audited or checked against queueing theory.
* **Headless quantitative DES engines (`ns-3`):** set the benchmark for discrete-event fidelity, repeatability, and `.pcap` tracing [2], [9], [10], yet require writing C++/Python programs, compiling multi-gigabyte Linux-centric toolchains, and inspecting results post-mortem via traces or offline animators such as *NetAnim*.
* **Linux-kernel, container, and hypervisor emulators (GNS3, Mininet, Kathará, CORE):** execute real network stacks and production routing daemons [5], [7], [13], [15], but require elevated OS privileges (`root`/`CAP_NET_ADMIN`), Docker daemons, or virtual machines with higher memory consumption [6], [8], [14], [16]. Because they run in wall-clock real time under the OS scheduler, they do not offer a deterministic microsecond logical clock or interactive rewind over exact internal node tables.
* **Lightweight visual teaching tools (Filius):** remove installation friction and support exploratory learning of basic Internet concepts [11], [12], but abstract away link physics and protocol fidelity: they do not model configurable finite FIFO queues with tail-drop, nanosecond-resolution serialization timing, or standard `.pcap` export for Wireshark.

**`wirestep`'s niche:** `wirestep` fills this gap with a decoupled, open-source Rust architecture combining (1) an auditable deterministic DES core modeling exact $t_{\text{tx}}$, $d_{\text{prop}}$, and finite `pfifo` queues, (2) Git-friendly declarative `.toml` scenarios and replayable command logs, (3) streaming `.pcap` (`tshark`-verified) and CSV export for analytical $D/D/1/K$ and Linux `tc` cross-validation, and (4) a privilege-free native desktop GUI featuring a logarithmic time scale and deterministic rewind from $t=0$.

### 2.1. Visual Positioning on an Auditable Rubric

To keep positioning transparent rather than arbitrary, each tool is scored across **3 orthogonal dimensions from 0 to 4** (12 binary criteria derived directly from Section 1):

* **X-Axis - Quantitative DES Rigor & Validation (0–4):** `X1` deterministic DES logical clock; `X2` first-class link bandwidth, propagation delay, and finite queue parameters; `X3` standard `.pcap` export verifiable in Wireshark/`tshark`; `X4` open-source auditable protocol stack and queue implementation without proprietary firmware.
* **Y-Axis - Visual Interactivity & Time Control (0–4):** `Y1` interactive real-time GUI canvas; `Y2` live packet-in-flight animation on links; `Y3` built-in visual header and internal node table inspection; `Y4` logarithmic microsecond/millisecond time scaling with deterministic rewind (*scrubber*).
* **Z-Dimension - Lightweight Portability & Open Reproducibility (0–4):** `Z1` 100% open-source license with no account login or proprietary images; `Z2` native Windows and Linux execution without `root`/`CAP_NET_ADMIN`, VMs, or Docker; `Z3` low disk/RAM footprint (no hypervisors, OS/container images, or multi-GB C++ builds); `Z4` plain-text scenarios suited for clean `git diff`.

| Tool | Paradigm | X-Axis (0-4) | Y-Axis (0-4) | Z-Dim (0–4) | Coordinates `[x, y]` |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Cisco Packet Tracer** | ⚪ Proprietary closed | 0 *(0+0+0+0)* | 3 *(1+1+1+0)* | 1 *(0+1+0+0)* | `[0.14, 0.68]` |
| **Filius** | 🟢 Open didactic | 1 *(0+0+0+1)* | 3 *(1+1+1+0)* | 3 *(1+1+1+0)* | `[0.32, 0.68]` |
| **GNS3** | 🟣 Emulator (VM/Linux) | 1 *(0+0+1+0)* | 1 *(1+0+0+0)* | 1 *(0+0+0+1)* | `[0.32, 0.32]` |
| **Kathará** | 🟣 Emulator (Docker) | 2 *(0+0+1+1)* | 0 *(0+0+0+0)* | 2 *(1+0+0+1)* | `[0.50, 0.14]` |
| **Mininet** | 🟣 Emulator (Linux) | 3 *(0+1+1+1)* | 0 *(0+0+0+0)* | 3 *(1+0+1+1)* | `[0.68, 0.14]` |
| **CORE** | 🟣 Emulator (Linux) | 3 *(0+1+1+1)* | 1 *(1+0+0+0)* | 3 *(1+0+1+1)* | `[0.68, 0.32]` |
| **`ns-3`** | 🔵 DES simulator (*headless*) | 4 *(1+1+1+1)* | 0 *(0+0+0+0)* | 2 *(1+0+0+1)* | `[0.86, 0.14]` |
| **`wirestep` (MVP target)** | 🟠 **Native interactive DES** | **4** *(1+1+1+1)* | **4** *(1+1+1+1)* | **4** *(1+1+1+1)* | **`[0.86, 0.86]`** |

```mermaid
---
config:
  quadrantChart:
    chartWidth: 720
    chartHeight: 540
    pointTextPadding: 18
    pointLabelFontSize: 14
    quadrantLabelFontSize: 15
    xAxisLabelFontSize: 14
    yAxisLabelFontSize: 14
    titleFontSize: 19
  themeVariables:
    quadrantInternalBorderStrokeFill: "#334155"
    quadrantExternalBorderStrokeFill: "#475569"
---
quadrantChart
    title wirestep SOTA Positioning (X, Y, Z)
    x-axis "Low DES rigor" --> "High DES rigor & .pcap"
    y-axis "CLI / headless" --> "GUI + time-travel"
    quadrant-1 "Operational gap (wirestep)"
    quadrant-2 "Visual didactic (no DES rigor)"
    quadrant-3 "Heavy emulation / non-DES"
    quadrant-4 "Quantitative / CLI without live GUI"
    "Packet Tracer (Z=1)": [0.14, 0.68] radius: 6, color: #CBD5E1, stroke-color: #F8FAFC, stroke-width: 2px
    "Filius (Z=3)": [0.32, 0.68] radius: 13, color: #22C55E, stroke-color: #86EFAC, stroke-width: 2px
    "GNS3 (Z=1)": [0.32, 0.32] radius: 6, color: #A855F7, stroke-color: #D8B4FE, stroke-width: 2px
    "Kathará (Z=2)": [0.50, 0.14] radius: 9, color: #A855F7, stroke-color: #D8B4FE, stroke-width: 2px
    "Mininet (Z=3)": [0.68, 0.14] radius: 13, color: #A855F7, stroke-color: #D8B4FE, stroke-width: 2px
    "CORE (Z=3)": [0.68, 0.32] radius: 13, color: #A855F7, stroke-color: #D8B4FE, stroke-width: 2px
    "ns-3 (Z=2)": [0.86, 0.14] radius: 9, color: #3B82F6, stroke-color: #93C5FD, stroke-width: 2px
    "wirestep MVP (Z=4)": [0.86, 0.86] radius: 16, color: #F97316, stroke-color: #FDBA74, stroke-width: 3px
```

*Linear axis mapping: $u = 0.14 + 0.18 \cdot \text{score}$. Bubble radius encodes `Z` (`Z=1..4` → `6`, `9`, `13`, `16` px) and bubble color matches the **Paradigm** column in the table above.*

---

## 3. MVP Functional & Non-Functional Requirements

### 3.1. Functional Requirements (`FR1`–`FR8`)

| ID | Functional Requirement | MVP Scope Summary | Explicit Scope Boundary | Verification |
| :--- | :--- | :--- | :--- | :--- |
| **FR1** | Declarative `.toml` v1 scenarios & command logs | Load and validate topologies (`simulation`, `nodes`, `links`, `traffic`) and replayable `CommandLog` sessions (`schema_version = 1`, `deny_unknown_fields`), with *Reload* support in `wirestep-gui`. | No visual CRUD topology editor or GUI-to-TOML save in MVP | `des_and_nodes.rs`, scenarios E1–E4 |
| **FR2** | Deterministic DES core, link physics & finite queues | Process events in total order `(SimTime(u64 ns), seq: u64)` with seeded `ChaCha8Rng`, modeling full-duplex links with integer $t_{\text{tx}} = \max(1, \lceil L \cdot 8 \cdot 10^9 / R \rceil)\text{ ns}$, $d_{\text{prop}} \ge 0$, probabilistic loss, and `QueueDiscipline` (`Pfifo` with `queue_packets` tail-drop). | No synthetic link jitter and no half-duplex CSMA/CD | `des_and_nodes.rs`, E2 analytical $D/D/1/K$ & Linux `tc htb+pfifo` |
| **FR3** | RFC-compliant binary L2/L3/L4 codecs & header tree | Implement custom binary codecs for Ethernet II (14 B, 60 B IEEE 802.3 minimum padding), ARP (RFC 826), IPv4 (RFC 791/1812, 20 B, 1500 B MTU, RFC 1071 checksum + TTL decrement recalculation), ICMPv4 (RFC 792 with 20+8 B payload and error-on-error suppression), UDP (RFC 768 with 12 B pseudo-header checksum and `0x0000 -> 0xFFFF`), plus shared `proto::decode::decode_frame`. | No IPv6, IPv4 options/fragmentation, 802.1Q VLANs, or TCP | `proto_oracle.rs` (`etherparse 0.17` oracle), `verify_pcap.sh` (`tshark`), E1–E3 |
| **FR4** | `Host`, `Switch L2`, and `Router L3` state machines | Implement `Host` (shared `ArpTable`, `ping`, ICMP `traceroute` matching `traceroute -I`, UDP CBR/burst), `Switch L2` (store-and-forward, MAC learning, `MacAgingSweep`, unicast/flooding), and `Router L3` (LPM via `ipnet::Ipv4Net` including `0.0.0.0/0`, TTL decrement, per-interface `ArpTable`, RFC 792 ICMP errors). | No STP, RIP/OSPF, DHCP, or DNS | `des_and_nodes.rs`, E1 (cold/warm ARP & `traceroute -I`), E2, E3 |
| **FR5** | Streaming `.pcap` and CSV metrics export | Provide `TraceSink` with `PcapSink` (`LINKTYPE_ETHERNET`, nanosecond header `0xa1b23c4d`, scoped to a single link/interface), `CsvSink` (`packets.csv`, `queue_series.csv`, `summary.csv` with L2 throughput, L4 goodput, mean/p95 latency, RFC 3550 jitter, and drop rate), and `NullSink`. | Single-link `.pcap` per export (multi-interface `.pcapng` deferred to future releases) | `verify_pcap.sh` (`tshark` strict checksum checks = 0 errors), E1–E4 |
| **FR6** | Headless CLI (`wirestep-cli`) | Expose `run` (scenario, `--commands`, `--seed`, `--pcap-link`/`--pcap-out`, `--csv-dir`) and `bench` (`--repeats` over `NullSink`) for batch experiments, `ping`/`traceroute` output, and scalability benchmarks. | Pure headless execution with zero GUI dependencies | `cli_contract.rs`, E1–E4 (10 / 100 / 1,000 nodes in E4) |
| **FR7** | Native desktop GUI (`wirestep-gui`), log time scale & rewind | Render a 2D canvas (*pan*, *zoom*, visual node dragging, link up/down and queue bars), animate leading/trailing packet edges, provide `Play/Pause/Step/Reset`, logarithmic speed (`10 µs/s`–`100 ms/s`), and a timeline scrubber re-simulating deterministically from $t=0$ over `CommandLog` to any $t_{\text{view}}$. | No in-memory snapshot database or force-directed auto-layout | `playback_logic.rs`, GUI E2E smoke checklist, E4 GUI footprint |
| **FR8** | Live inspection at $t_{\text{view}}$ & runtime commands | Inspect any packet's L2/L3/L4 header tree + hex dump (`proto::decode`), node MAC/ARP/route tables and per-port queue plot (`NodeView`/`LinkView` + `egui_plot`), trigger runtime commands (`CutLink`, `RestoreLink`, `InjectPing`, `InjectTraceroute`, `StartUdp`) with future-log truncation when rewound, and export `.pcap` via native file dialogs (`rfd`). | Topology remains immutable during simulation (edits go via `.toml` + *Reload*) | `des_and_nodes.rs`, `playback_logic.rs`, E3, GUI E2E checklist |

### 3.2. Non-Functional Requirements (`NFR1`–`NFR5`)

| ID | Non-Functional Requirement | Measurable Target / Design Constraint | Verification |
| :--- | :--- | :--- | :--- |
| **NFR1** | Strict determinism & mechanical CI enforcement | Identical `.toml`, `seed`, and `CommandLog` inputs must yield byte-identical CSV and `.pcap` outputs. Crate-local `crates/wirestep-core/clippy.toml` (with no workspace-root `clippy.toml`) forbids `HashMap`, `HashSet`, `Instant`, `SystemTime`, `ThreadRng`, `rand::thread_rng`, `rand::random`, and `SeedableRng::from_entropy` in `wirestep-core` only. | `cargo clippy --workspace --all-targets -- -D warnings`, `workspace_deps_smoke.rs`, `des_and_nodes.rs` |
| **NFR2** | Strict input validation & L2 broadcast storm protection | Malformed `.toml` files, `schema_version != 1`, unknown keys, zero bandwidth/queue limits, IP/MAC collisions, or UDP payloads exceeding 1500 B MTU fail cleanly with structured errors (zero panics). Hard limits (`max_sim_time_ns`, `max_events`, `max_events_per_ms`) trip `CircuitBreakerTripped` on cyclic L2 topologies without freezing the GUI. | `des_and_nodes.rs`, E3, cyclic L2 topology check |
| **NFR3** | SemVer public boundary & open-source modularity | 3-crate workspace isolating `wirestep-core` from CLI/GUI dependencies (`etherparse` strictly in `[dev-dependencies]`), curated `pub` facade with `pub(crate)` internals, `#[non_exhaustive]` on evolving public enums, leaf-module confinement for `toml`/`pcap-file`/`csv` (`scenario.rs`, `export/`), and full OSS documentation (`LICENSE-*`, `README`, `CONTRIBUTING`, `ARCHITECTURE`, `CHANGELOG`). | `workspace_deps_smoke.rs`, manifest tests, CI |
| **NFR4** | Bounded memory & smooth 60 FPS UI | CLI sinks stream in $O(1)$ RAM relative to total simulated packets (`PcapSink`, `CsvSink`, `NullSink`). Single-threaded `wirestep-gui` enforces a 4–6 ms/frame simulation budget (`std::time::Instant`), bounds `GuiFrameBuffer` to 4,096 frames, debounces scrubber seeks, and flags seeks exceeding 50 ms. | E4 (`wirestep-gui --release` RSS/startup & `wirestep-cli bench` 10/100/1,000 nodes), `playback_logic.rs` |
| **NFR5** | Cross-platform portability & reproducible validation harness | Builds cleanly on stable Rust (edition 2021) across Windows and Linux with zero native C `libpcap` dependency, frozen `Cargo.lock` with aligned `egui`/`eframe`/`egui_plot 0.29`, LF line endings (`.gitattributes`), and an idempotent Linux validation preflight (`validation/check_ubuntu_vm.sh`). | GitHub Actions CI (Linux + Windows), `cargo tree -d`, `validation/check_ubuntu_vm.sh`, E1–E4 |

---

## 4. References & Official Sources

### 4.1. Academic Literature

1. J. Gomez, E. F. Kfoury, J. Crichigno, and G. Srivastava, "A Survey on Network Simulators, Emulators, and Testbeds Used for Research and Education," *Computer Networks*, Elsevier, 2023. DOI: [10.1016/j.comnet.2023.110054](https://doi.org/10.1016/j.comnet.2023.110054) (OpenAlex: [W4387399999](https://openalex.org/W4387399999)).
2. E. Weingärtner, H. vom Lehn, and K. Wehrle, "A Performance Comparison of Recent Network Simulators," in *IEEE International Conference on Communications (ICC)*, 2009. DOI: [10.1109/icc.2009.5198657](https://doi.org/10.1109/icc.2009.5198657) (OpenAlex: [W2137137455](https://openalex.org/W2137137455)).
3. J. Janitor, F. Jakab, and K. Kniewald, "Visual Learning Tools for Teaching/Learning Computer Networks: Cisco Networking Academy and Packet Tracer," in *International Conference on Networking and Services (ICNS)*, 2010. DOI: [10.1109/icns.2010.55](https://doi.org/10.1109/icns.2010.55) (OpenAlex: [W2170339060](https://openalex.org/W2170339060)).
4. J. Allison, "Simulation-Based Learning via Cisco Packet Tracer to Enhance the Teaching of Computer Networks," in *ACM Conference on Innovation and Technology in Computer Science Education (ITiCSE)*, 2022. DOI: [10.1145/3502718.3524739](https://doi.org/10.1145/3502718.3524739) (OpenAlex: [W4284894422](https://openalex.org/W4284894422)).
5. P. Gil, G. J. Garcia, A. Delgado, R. M. Medina, and A. Calderon, "Computer networks virtualization with GNS3: Evaluating a solution to optimize resources and achieve a distance learning," in *IEEE Frontiers in Education Conference (FIE)*, 2014. DOI: [10.1109/fie.2014.7044343](https://doi.org/10.1109/fie.2014.7044343) (OpenAlex: [W2068280996](https://openalex.org/W2068280996)).
6. R. Emiliano and M. Antunes, "Automatic network configuration in virtualized environment using GNS3," in *IEEE International Conference on Computer Science & Education (ICCSE)*, 2015. DOI: [10.1109/iccse.2015.7250212](https://doi.org/10.1109/iccse.2015.7250212) (OpenAlex: [W1574929047](https://openalex.org/W1574929047)).
7. B. Lantz, B. Heller, and N. McKeown, "A network in a laptop: rapid prototyping for software-defined networks," in *ACM Workshop on Hot Topics in Networks (HotNets)*, 2010. DOI: [10.1145/1868447.1868466](https://doi.org/10.1145/1868447.1868466) (OpenAlex: [W2136451165](https://openalex.org/W2136451165)).
8. N. Handigol, B. Heller, V. Jeyakumar, B. Lantz, and N. McKeown, "Reproducible network experiments using container-based emulation," in *ACM International Conference on emerging Networking EXperiments and Technologies (CoNEXT)*, 2012. DOI: [10.1145/2413176.2413206](https://doi.org/10.1145/2413176.2413206) (OpenAlex: [W2098081907](https://openalex.org/W2098081907)).
9. G. F. Riley and T. R. Henderson, "The ns-3 Network Simulator," in *Modeling and Tools for Network Simulation*, Springer, 2010. DOI: [10.1007/978-3-642-12331-3_2](https://doi.org/10.1007/978-3-642-12331-3_2) (OpenAlex: [W170020907](https://openalex.org/W170020907)).
10. L. Campanile, M. Gribaudo, M. Iacono, F. Marulli, and M. Mastroianni, "Computer Network Simulation with ns-3: A Systematic Literature Review," *Electronics*, vol. 9, no. 2, art. 272, 2020 (CC-BY). DOI: [10.3390/electronics9020272](https://doi.org/10.3390/electronics9020272) (OpenAlex: [W3005228016](https://openalex.org/W3005228016)).
11. S. Freischlad, *Entwicklung und Erprobung des didaktischen Systems Internetworking im Informatikunterricht*, Doctoral Dissertation, Universität Siegen, 2009. OPUS Siegen Repository: [ubsi/405](https://dspace.ub.uni-siegen.de/handle/ubsi/405) (OpenAlex: [W2402310992](https://openalex.org/W2402310992)).
12. S. Freischlad, "Design of Exercises and Test Items for Internetworking Based on a Framework of Exercise Classes," *IFIP International Federation for Information Processing*, Springer, 2008. DOI: [10.1007/978-0-387-09729-9_40](https://doi.org/10.1007/978-0-387-09729-9_40) (OpenAlex: [W1511979766](https://openalex.org/W1511979766)).
13. G. Bonofiglio, V. Iovinella, G. Lospoto, and G. Di Battista, "Kathará: A container-based framework for implementing network function virtualization and software defined networks," in *IEEE/IFIP Network Operations and Management Symposium (NOMS)*, 2018. DOI: [10.1109/noms.2018.8406267](https://doi.org/10.1109/noms.2018.8406267) (OpenAlex: [W2824525340](https://openalex.org/W2824525340)).
14. M. Scazzariello, L. Ariemma, and T. Caiazzi, "Kathará: A Lightweight Network Emulation System," in *IEEE/IFIP Network Operations and Management Symposium (NOMS)*, 2020. DOI: [10.1109/noms47738.2020.9110351](https://doi.org/10.1109/noms47738.2020.9110351) (OpenAlex: [W3035115393](https://openalex.org/W3035115393)).
15. J. Ahrenholz, C. B. Danilov, T. R. Henderson, and J. H. Kim, "CORE: A real-time network emulator," in *IEEE Military Communications Conference (MILCOM)*, 2008. DOI: [10.1109/milcom.2008.4753614](https://doi.org/10.1109/milcom.2008.4753614) (OpenAlex: [W2165855437](https://openalex.org/W2165855437)).
16. J. Ahrenholz, "Comparison of CORE network emulation platforms," in *IEEE Military Communications Conference (MILCOM)*, 2010. DOI: [10.1109/milcom.2010.5680218](https://doi.org/10.1109/milcom.2010.5680218) (OpenAlex: [W1979908518](https://openalex.org/W1979908518)).

### 4.2. Official Project Documentation & Repositories

* **Cisco Packet Tracer:** Cisco Networking Academy - https://www.netacad.com/
* **GNS3:** Official Documentation (`GPLv3`) - https://docs.gns3.com/
* **Mininet:** Official Repository (`BSD-3-Clause`) - https://github.com/mininet/mininet
* **`ns-3`:** Official Portal (`GPLv2`) and *NetAnim* docs - https://www.nsnam.org/
* **Filius:** Official Educational Portal (`GPLv2/GPLv3`) - https://www.lernsoftware-filius.de/
* **Kathará:** Official Portal & Repository (`GPLv3`) - https://www.kathara.org/ and https://github.com/KatharaFramework/Kathara
* **CORE:** Official Repository (`BSD-2-Clause`) - https://github.com/coreemu/core
