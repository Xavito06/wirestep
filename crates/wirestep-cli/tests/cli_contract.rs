use std::process::Command;

#[test]
fn help_lists_run_and_bench_subcommands() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .arg("--help")
        .output()
        .expect("run wirestep-cli --help");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("run"));
    assert!(stdout.contains("bench"));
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
fn run_rejects_pcap_link_without_pcap_out() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args(["run", "scenario.toml", "--pcap-link", "link_a_s1"])
        .output()
        .expect("run wirestep-cli with incomplete pcap flags");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--pcap-out"));
}

#[test]
fn run_rejects_pcap_out_without_pcap_link() {
    let out = Command::new(env!("CARGO_BIN_EXE_wirestep-cli"))
        .args(["run", "scenario.toml", "--pcap-out", "capture.pcap"])
        .output()
        .expect("run wirestep-cli with incomplete pcap flags");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--pcap-link"));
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
            "--pcap-link",
            "link_a_s1",
            "--pcap-out",
            "capture.pcap",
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
