use std::process::Command;

#[test]
fn help_lists_run_and_bench_subcommands() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .arg("--help")
        .output()
        .expect("run wirestep-cli --help");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let commands_section = stdout
        .split_once("Commands:")
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("expected `Commands:` section in --help output, got:\n{stdout}"));
    for subcmd in ["run", "bench"] {
        assert!(
            commands_section
                .lines()
                .any(|line| line.split_whitespace().next() == Some(subcmd)),
            "expected `{subcmd}` subcommand under Commands:, got:\n{stdout}"
        );
    }
}

#[test]
fn version_matches_wirestep_core_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .arg("--version")
        .output()
        .expect("run wirestep-cli --version");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(wirestep_core::CORE_VERSION),
        "expected version {}, got: {stdout}",
        wirestep_core::CORE_VERSION
    );
}

#[test]
fn run_rejects_pcap_iface_without_pcap_out() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args(["run", "scenario.toml", "--pcap-iface", "host_a:eth0"])
        .output()
        .expect("run wirestep-cli with pcap-iface without pcap-out");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--pcap-out"));
}

#[test]
fn run_rejects_malformed_pcap_iface() {
    for invalid in [
        "host_a",
        ":eth0",
        "host_a:",
        ":",
        "host_a:eth0:0",
        "host a:eth0",
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
            .args([
                "run",
                "scenario.toml",
                "--pcap-out",
                "capture.pcapng",
                "--pcap-iface",
                invalid,
            ])
            .output()
            .expect("run wirestep-cli with malformed pcap-iface");
        assert!(
            !out.status.success(),
            "run must reject malformed --pcap-iface `{invalid}`"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("--pcap-iface"),
            "expected --pcap-iface error for `{invalid}`, got:\n{stderr}"
        );
    }
}

#[test]
fn run_accepts_pcap_out_without_pcap_iface_for_all_interfaces() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args(["run", "scenario.toml", "--pcap-out", "capture.pcapng"])
        .output()
        .expect("run wirestep-cli with standalone pcap-out");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Phase 2"),
        "expected clean Phase 1 stub message, got: {stderr}"
    );
}

#[test]
fn run_accepts_commands_and_seed_flags() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args([
            "run",
            "scenario.toml",
            "--commands",
            "session.toml",
            "--seed",
            "7",
        ])
        .output()
        .expect("run wirestep-cli run with commands and seed");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Phase 2"),
        "expected clean Phase 1 stub message, got: {stderr}"
    );
}

#[test]
fn run_accepts_paired_pcap_and_csv_flags() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args([
            "run",
            "scenario.toml",
            "--pcap-out",
            "capture.pcapng",
            "--pcap-iface",
            "host_a:eth0",
            "--csv-dir",
            "out_csv",
        ])
        .output()
        .expect("run wirestep-cli run with paired pcap and csv flags");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Phase 2"),
        "expected clean Phase 1 stub message, got: {stderr}"
    );
}

#[test]
fn bench_accepts_scenario_commands_seed_and_repeats_flags() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args([
            "bench",
            "scenario.toml",
            "--commands",
            "session.toml",
            "--seed",
            "7",
            "--repeats",
            "3",
        ])
        .output()
        .expect("run wirestep-cli bench");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Phase 2"),
        "expected clean Phase 1 stub message, got: {stderr}"
    );
}

#[test]
fn bench_rejects_zero_repeats() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args(["bench", "scenario.toml", "--repeats", "0"])
        .output()
        .expect("run wirestep-cli bench with zero repeats");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--repeats"));
}

#[test]
fn cli_rejects_seed_above_i64_max() {
    let too_large = (i64::MAX.cast_unsigned() + 1).to_string();
    for subcmd in ["run", "bench"] {
        let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
            .args([subcmd, "scenario.toml", "--seed", &too_large])
            .output()
            .expect("run wirestep-cli with out-of-range seed");
        assert!(
            !out.status.success(),
            "{subcmd} must reject --seed > i64::MAX"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("--seed"));
    }
}
