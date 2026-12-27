#!/usr/bin/env bash
set -euo pipefail

# Preflight verification script for the Ubuntu validation VM (wirestep Phase 1 / Phase 5).
# Verifies OS/kernel version, Rust toolchain (>= MSRV 1.89.0) + C linker, Linux networking/emulation
# prerequisites (ip netns, ethtool offload neutralization, tc htb+pfifo separated from netem,
# tc JSON stats), packet capture/dissection tools, matplotlib, and wirestep-gui build libraries.

MSRV="1.89.0"

if [[ -r /etc/os-release ]]; then
  # shellcheck source=/dev/null
  . /etc/os-release
  echo "[OK] Detected OS: ${PRETTY_NAME:-unknown} (kernel $(uname -r))"
  if [[ "${ID:-}" == "ubuntu" && -n "${VERSION_ID:-}" ]]; then
    if ! printf '24.04\n%s\n' "$VERSION_ID" | sort -V -C; then
      echo "[WARN] Ubuntu ${VERSION_ID} detected; prebuilt GitHub Release binaries target Ubuntu 24.04 (glibc 2.39). Build from source or use Ubuntu 24.04 LTS." >&2
    fi
  fi
else
  echo "[WARN] /etc/os-release not readable (kernel $(uname -r))" >&2
fi

REQUIRED_BINS=(ip tc ethtool tcpdump tshark traceroute ping python3 pkg-config cc nproc taskset chrt)
missing_bins=()
for bin in "${REQUIRED_BINS[@]}"; do
  if ! command -v "$bin" >/dev/null 2>&1; then
    missing_bins+=("$bin")
  fi
done

if (( ${#missing_bins[@]} > 0 )); then
  echo "[FAIL] Missing required CLI tools: ${missing_bins[*]}" >&2
  echo "       Install on Ubuntu with: sudo apt-get update && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y build-essential iproute2 ethtool tcpdump tshark traceroute iputils-ping python3 python3-matplotlib pkg-config (taskset/chrt come from util-linux; nproc from coreutils)" >&2
  exit 1
fi
echo "[OK] Required CLI tools present: ${REQUIRED_BINS[*]}"

# Resolve cargo/rustc even when invoked via `sudo` (Ubuntu secure_path drops ~/.cargo/bin).
cargo_bin="$(command -v cargo || true)"
rustc_bin="$(command -v rustc || true)"
rustup_home="${RUSTUP_HOME:-}"
cargo_home="${CARGO_HOME:-}"

if [[ ( -z "$cargo_bin" || -z "$rustc_bin" ) && -n "${SUDO_USER:-}" ]]; then
  sudo_home="$(getent passwd "$SUDO_USER" | cut -d: -f6 || true)"
  if [[ -n "$sudo_home" ]]; then
    if [[ -z "$cargo_bin" && -x "${sudo_home}/.cargo/bin/cargo" ]]; then
      cargo_bin="${sudo_home}/.cargo/bin/cargo"
    fi
    if [[ -z "$rustc_bin" && -x "${sudo_home}/.cargo/bin/rustc" ]]; then
      rustc_bin="${sudo_home}/.cargo/bin/rustc"
    fi
    if [[ -z "$rustup_home" && -d "${sudo_home}/.rustup" ]]; then
      rustup_home="${sudo_home}/.rustup"
    fi
    if [[ -z "$cargo_home" && -d "${sudo_home}/.cargo" ]]; then
      cargo_home="${sudo_home}/.cargo"
    fi
  fi
fi

if [[ -z "$cargo_bin" || -z "$rustc_bin" ]]; then
  echo "[FAIL] cargo/rustc not found in PATH or invoking user's ~/.cargo/bin (install Rust >= ${MSRV} via https://rustup.rs)." >&2
  exit 1
fi

if ! rustc_version_out="$(
  RUSTUP_HOME="${rustup_home:-${HOME}/.rustup}" \
  CARGO_HOME="${cargo_home:-${HOME}/.cargo}" \
  "$rustc_bin" --version 2>&1
)"; then
  echo "[FAIL] Failed to query rustc version via '${rustc_bin}': ${rustc_version_out}" >&2
  exit 1
fi
rustc_ver="$(awk '{print $2}' <<< "$rustc_version_out" | cut -d- -f1)"
if [[ -z "$rustc_ver" ]] || ! printf '%s\n%s\n' "$MSRV" "$rustc_ver" | sort -V -C; then
  echo "[FAIL] rustc ${rustc_ver:-unknown} < MSRV ${MSRV} (got: ${rustc_version_out})." >&2
  exit 1
fi
echo "[OK] Rust toolchain present (${rustc_version_out}, >= MSRV ${MSRV})"

cpu_count="$(nproc)"
if (( cpu_count < 2 )); then
  echo "[FAIL] At least 2 vCPUs are required (nproc=${cpu_count}) so udp_probe.py can be pinned away from veth/htb softirqs." >&2
  exit 1
fi
echo "[OK] CPU count check passed (nproc=${cpu_count} >= 2)"

tcpdump_help="$(tcpdump --help 2>&1 || true)"
if [[ "$tcpdump_help" != *"time-stamp-precision"* ]]; then
  echo "[FAIL] tcpdump does not report --time-stamp-precision=nano support." >&2
  exit 1
fi
echo "[OK] tcpdump supports --time-stamp-precision=nano"

if ! python3 -c "import matplotlib" >/dev/null 2>&1; then
  echo "[FAIL] Python module 'matplotlib' is not importable by python3." >&2
  echo "       Install on Ubuntu with: sudo apt-get install -y python3-matplotlib" >&2
  exit 1
fi
echo "[OK] Python matplotlib import succeeded"

if ! pkg-config --exists xkbcommon xcb-render xcb-shape xcb-xfixes; then
  echo "[FAIL] Missing GUI build libraries for pkg-config (xkbcommon, xcb-render, xcb-shape, xcb-xfixes)." >&2
  echo "       Install on Ubuntu with: sudo apt-get install -y pkg-config libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev" >&2
  exit 1
fi
echo "[OK] GUI build libraries present (xkbcommon, xcb-render, xcb-shape, xcb-xfixes)"

if [[ $EUID -ne 0 ]]; then
  echo "[FAIL] Root privileges are required to test ip netns and tc qdiscs." >&2
  echo "       Re-run with: sudo ./validation/check_ubuntu_vm.sh" >&2
  exit 1
fi
echo "[OK] Running with root privileges (EUID=0)"

NS="wirestep_preflight_$$"
# Invoked indirectly via `trap cleanup EXIT`.
# shellcheck disable=SC2329
cleanup() {
  ip netns del "$NS" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

ip netns add "$NS"
ip -n "$NS" link set lo up
if ! ip -n "$NS" link add veth_a type veth peer name veth_b; then
  echo "[FAIL] Could not create veth pair inside '$NS' (ensure Linux kernel module 'veth' is available)." >&2
  exit 1
fi
ip -n "$NS" link set veth_a up
ip -n "$NS" link set veth_b up
if ! ip -n "$NS" link add br0 type bridge; then
  echo "[FAIL] Could not create Linux bridge 'br0' inside '$NS' (ensure kernel module 'bridge' is available)." >&2
  exit 1
fi
ip -n "$NS" link set br0 up
echo "[OK] Created temporary network namespace '$NS' with veth_a <-> veth_b and bridge br0"

# Neutralize checksum (CHECKSUM_PARTIAL) and segmentation offloads (TSO/GSO/GRO) on both veth ends
# so tcpdump/tshark observe finalized UDP/IP checksums and htb/netem meter MTU-sized frames.
if ! {
  ip netns exec "$NS" ethtool -K veth_a tx off rx off tso off gso off gro off >/dev/null &&
  ip netns exec "$NS" ethtool -K veth_b tx off rx off tso off gso off gro off >/dev/null
}; then
  echo "[FAIL] Could not disable tx/rx/tso/gso/gro offloads via ethtool on veth_a/veth_b." >&2
  exit 1
fi
echo "[OK] Disabled tx/rx/tso/gso/gro offloads on veth_a and veth_b"

# Keep rate limiting + finite FIFO queue (htb + pfifo) on veth_a separated from netem delay on veth_b.
if ! {
  ip netns exec "$NS" tc qdisc add dev veth_a root handle 1: htb default 10 &&
  ip netns exec "$NS" tc class add dev veth_a parent 1: classid 1:10 htb rate 10mbit ceil 10mbit burst 1600b cburst 1600b &&
  ip netns exec "$NS" tc qdisc add dev veth_a parent 1:10 handle 10: pfifo limit 16
}; then
  echo "[FAIL] Could not attach htb+pfifo on veth_a (ensure kernel module 'sch_htb' is available; on Ubuntu try: sudo apt-get install -y linux-modules-extra-\$(uname -r))." >&2
  exit 1
fi
echo "[OK] Attached htb (10mbit) + pfifo (limit 16) on veth_a"

if ! ip netns exec "$NS" tc qdisc add dev veth_b root netem delay 1ms limit 10000; then
  echo "[FAIL] Could not attach netem on veth_b (ensure kernel module 'sch_netem' is available; on Ubuntu try: sudo apt-get install -y linux-modules-extra-\$(uname -r))." >&2
  exit 1
fi
echo "[OK] Attached separated netem (delay 1ms, limit 10000) on veth_b"

qdisc_a_json="$(ip netns exec "$NS" tc -s -j qdisc show dev veth_a)"
printf '%s\n' "$qdisc_a_json" | python3 -c '
import json, sys
data = json.load(sys.stdin)
if not isinstance(data, list):
    raise SystemExit(f"Expected JSON list for veth_a, got {type(data).__name__}")
by_kind = {entry.get("kind"): entry for entry in data if isinstance(entry, dict)}
required_kinds = {"htb", "pfifo"}
if not required_kinds.issubset(by_kind):
    raise SystemExit(f"Expected qdiscs {sorted(required_kinds)}, got {sorted(k for k in by_kind if k is not None)}")
required_stats = {"bytes", "packets", "drops", "qlen"}
for kind in sorted(required_kinds):
    missing = required_stats.difference(by_kind[kind].keys())
    if missing:
        raise SystemExit(f"Missing tc -s stats keys {sorted(missing)} on veth_a {kind} qdisc")
'

qdisc_b_json="$(ip netns exec "$NS" tc -s -j qdisc show dev veth_b)"
printf '%s\n' "$qdisc_b_json" | python3 -c '
import json, sys
data = json.load(sys.stdin)
if not isinstance(data, list):
    raise SystemExit(f"Expected JSON list for veth_b, got {type(data).__name__}")
by_kind = {entry.get("kind"): entry for entry in data if isinstance(entry, dict)}
if "netem" not in by_kind:
    raise SystemExit(f"Expected netem qdisc on veth_b, got {sorted(k for k in by_kind if k is not None)}")
required_stats = {"bytes", "packets", "drops", "qlen"}
missing = required_stats.difference(by_kind["netem"].keys())
if missing:
    raise SystemExit(f"Missing tc -s stats keys {sorted(missing)} on veth_b netem qdisc")
'
echo "[OK] Verified tc -s -j qdisc JSON output and stats on veth_a (htb+pfifo) and veth_b (netem)"

echo "[OK] Ubuntu VM preflight check passed."
exit 0
