#!/usr/bin/env bash
set -euo pipefail

# Preflight verification script for the Ubuntu validation VM (wirestep Phase 1 / Phase 5).
# Verifies Linux networking/emulation prerequisites (ip netns, tc htb+pfifo separated from netem,
# tc JSON stats), packet capture/dissection tools, matplotlib, and wirestep-gui build libraries.

REQUIRED_BINS=(ip tc tcpdump tshark python3 pkg-config)
missing_bins=()
for bin in "${REQUIRED_BINS[@]}"; do
  if ! command -v "$bin" >/dev/null 2>&1; then
    missing_bins+=("$bin")
  fi
done

if (( ${#missing_bins[@]} > 0 )); then
  echo "[FAIL] Missing required CLI tools: ${missing_bins[*]}" >&2
  echo "       Install on Ubuntu with: sudo apt-get update && sudo apt-get install -y iproute2 tcpdump tshark python3 python3-matplotlib pkg-config" >&2
  exit 1
fi
echo "[OK] Required CLI tools present: ${REQUIRED_BINS[*]}"

if ! python3 -c "import matplotlib" >/dev/null 2>&1; then
  echo "[FAIL] Python module 'matplotlib' is not importable by python3." >&2
  echo "       Install on Ubuntu with: sudo apt-get install -y python3-matplotlib" >&2
  exit 1
fi
echo "[OK] Python matplotlib import succeeded"

if ! pkg-config --exists gtk+-3.0 xkbcommon; then
  echo "[FAIL] Missing GUI build libraries for pkg-config (gtk+-3.0 and/or xkbcommon)." >&2
  echo "       Install on Ubuntu with: sudo apt-get install -y pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev" >&2
  exit 1
fi
echo "[OK] GUI build libraries present (gtk+-3.0, xkbcommon)"

if [[ $EUID -ne 0 ]]; then
  echo "[FAIL] Root privileges are required to test ip netns and tc qdiscs." >&2
  echo "       Re-run with: sudo ./validation/check_ubuntu_vm.sh" >&2
  exit 1
fi
echo "[OK] Running with root privileges (EUID=0)"

NS="wirestep_preflight_$$"
cleanup() {
  ip netns del "$NS" 2>/dev/null || true
}
trap cleanup EXIT

ip netns add "$NS"
ip -n "$NS" link set lo up
ip -n "$NS" link add veth_a type veth peer name veth_b
ip -n "$NS" link set veth_a up
ip -n "$NS" link set veth_b up
echo "[OK] Created temporary network namespace '$NS' with veth_a <-> veth_b"

# Keep rate limiting + finite FIFO queue (htb + pfifo) on veth_a separated from netem delay on veth_b.
ip netns exec "$NS" tc qdisc add dev veth_a root handle 1: htb default 10
ip netns exec "$NS" tc class add dev veth_a parent 1: classid 1:10 htb rate 10mbit ceil 10mbit burst 1600b cburst 1600b
ip netns exec "$NS" tc qdisc add dev veth_a parent 1:10 handle 10: pfifo limit 16
echo "[OK] Attached htb (10mbit) + pfifo (limit 16) on veth_a"

ip netns exec "$NS" tc qdisc add dev veth_b root netem delay 1ms limit 10000
echo "[OK] Attached separated netem (delay 1ms, limit 10000) on veth_b"

qdisc_a_json="$(ip netns exec "$NS" tc -s -j qdisc show dev veth_a)"
printf '%s\n' "$qdisc_a_json" | python3 -c '
import json, sys
data = json.load(sys.stdin)
kinds = {entry.get("kind") for entry in data}
required = {"htb", "pfifo"}
if not required.issubset(kinds):
    raise SystemExit(f"Expected qdiscs {sorted(required)}, got {sorted(kinds)}")
'

qdisc_b_json="$(ip netns exec "$NS" tc -s -j qdisc show dev veth_b)"
printf '%s\n' "$qdisc_b_json" | python3 -c '
import json, sys
data = json.load(sys.stdin)
kinds = {entry.get("kind") for entry in data}
if "netem" not in kinds:
    raise SystemExit(f"Expected netem qdisc on veth_b, got {sorted(kinds)}")
'
echo "[OK] Verified tc -s -j qdisc JSON output on veth_a (htb+pfifo) and veth_b (netem)"

echo "[OK] Ubuntu VM preflight check passed."
exit 0
