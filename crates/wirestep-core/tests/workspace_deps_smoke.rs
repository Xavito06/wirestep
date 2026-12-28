use std::borrow::Cow;
use std::fs;
use std::io::Cursor;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use etherparse::{NetSlice, SlicedPacket};
use ipnet::Ipv4Net;
use pcap_file::pcapng::blocks::enhanced_packet::{EnhancedPacketBlock, EnhancedPacketOption};
use pcap_file::pcapng::blocks::interface_description::{
    InterfaceDescriptionBlock, InterfaceDescriptionOption,
};
use pcap_file::pcapng::blocks::interface_statistics::{
    InterfaceStatisticsBlock, InterfaceStatisticsOption,
};
use pcap_file::pcapng::{Block, PcapNgBlock, PcapNgReader, PcapNgWriter};
use pcap_file::{DataLink, Endianness};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

#[test]
fn core_version_is_exposed() {
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root_manifest =
        fs::read_to_string(root_dir.join("Cargo.toml")).expect("read workspace Cargo.toml");
    let root_doc: toml::Value = toml::from_str(&root_manifest).expect("valid workspace Cargo.toml");
    let expected_version = root_doc["workspace"]["package"]["version"]
        .as_str()
        .expect("[workspace.package].version string");

    assert_eq!(wirestep_core::CORE_VERSION, expected_version);
    let parts: Vec<&str> = wirestep_core::CORE_VERSION.split('.').collect();
    assert_eq!(
        parts.len(),
        3,
        "CORE_VERSION must be a 3-part SemVer string"
    );
    assert!(
        parts.iter().all(|p| p.parse::<u64>().is_ok()),
        "CORE_VERSION components must be numeric, got {}",
        wirestep_core::CORE_VERSION
    );
}

#[test]
fn wirestep_core_manifest_isolates_cli_gui_and_oracle_deps() {
    let manifest_text = include_str!("../Cargo.toml");
    let doc: toml::Value = toml::from_str(manifest_text).expect("valid Cargo.toml");
    let deps = doc["dependencies"]
        .as_table()
        .expect("[dependencies] table");
    let dev_deps = doc["dev-dependencies"]
        .as_table()
        .expect("[dev-dependencies] table");

    for forbidden in [
        "clap",
        "eframe",
        "egui",
        "egui_plot",
        "rfd",
        "etherparse",
        "getrandom",
    ] {
        assert!(
            !deps.contains_key(forbidden),
            "wirestep-core [dependencies] must not contain {forbidden}"
        );
    }
    assert!(
        dev_deps.contains_key("etherparse"),
        "etherparse oracle must be in [dev-dependencies]"
    );

    let cli_manifest_text = include_str!("../../wirestep-cli/Cargo.toml");
    let cli_doc: toml::Value =
        toml::from_str(cli_manifest_text).expect("valid wirestep-cli Cargo.toml");
    let cli_deps = cli_doc["dependencies"]
        .as_table()
        .expect("wirestep-cli [dependencies] table");
    for forbidden_gui in ["eframe", "egui", "egui_plot", "rfd", "etherparse"] {
        assert!(
            !cli_deps.contains_key(forbidden_gui),
            "wirestep-cli [dependencies] must not contain {forbidden_gui}"
        );
    }
}

#[test]
fn workspace_disables_os_entropy_features_in_rand_crates() {
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root_manifest =
        fs::read_to_string(root_dir.join("Cargo.toml")).expect("read workspace Cargo.toml");
    let root_doc: toml::Value = toml::from_str(&root_manifest).expect("valid workspace Cargo.toml");
    let ws_deps = root_doc["workspace"]["dependencies"]
        .as_table()
        .expect("[workspace.dependencies] table");

    for crate_name in ["rand", "rand_chacha"] {
        let entry = ws_deps
            .get(crate_name)
            .and_then(toml::Value::as_table)
            .unwrap_or_else(|| {
                panic!("{crate_name} in [workspace.dependencies] must be a table disabling default-features")
            });
        assert_eq!(
            entry.get("default-features").and_then(toml::Value::as_bool),
            Some(false),
            "{crate_name} must set default-features = false to exclude OS entropy and getrandom"
        );
    }

    let core_manifest = include_str!("../Cargo.toml");
    let core_doc: toml::Value =
        toml::from_str(core_manifest).expect("valid wirestep-core Cargo.toml");
    let core_deps = core_doc["dependencies"]
        .as_table()
        .expect("wirestep-core [dependencies] table");
    for crate_name in ["rand", "rand_chacha"] {
        if let Some(tbl) = core_deps.get(crate_name).and_then(toml::Value::as_table) {
            assert_ne!(
                tbl.get("default-features").and_then(toml::Value::as_bool),
                Some(true),
                "wirestep-core must not re-enable default-features on {crate_name}"
            );
            let features: Vec<&str> = tbl
                .get("features")
                .and_then(toml::Value::as_array)
                .map(|arr| arr.iter().filter_map(toml::Value::as_str).collect())
                .unwrap_or_default();
            for forbidden_feat in ["std", "std_rng", "getrandom"] {
                assert!(
                    !features.contains(&forbidden_feat),
                    "wirestep-core must not enable `{forbidden_feat}` on {crate_name}"
                );
            }
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "integration test resolves the active cargo binary via the CARGO env var"
    )]
    let cargo_bin = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let tree_out = std::process::Command::new(cargo_bin)
        .current_dir(&root_dir)
        .args([
            "tree",
            "-p",
            "wirestep-core",
            "-e",
            "normal",
            "--target",
            "all",
            "--locked",
        ])
        .output()
        .expect("run cargo tree -p wirestep-core");
    assert!(
        tree_out.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&tree_out.stderr)
    );
    let tree_stdout = String::from_utf8_lossy(&tree_out.stdout);
    assert!(
        !tree_stdout.contains("getrandom"),
        "wirestep-core dependency tree across all targets must exclude `getrandom`, got:\n{tree_stdout}"
    );
}

#[test]
fn wirestep_core_clippy_toml_guards_determinism_without_root_config() {
    let clippy_text = include_str!("../clippy.toml");
    let doc: toml::Value = toml::from_str(clippy_text).expect("valid clippy.toml");
    let types = doc["disallowed-types"]
        .as_array()
        .expect("disallowed-types array");
    let type_paths: Vec<&str> = types
        .iter()
        .filter_map(|e| {
            e.get("path")
                .and_then(toml::Value::as_str)
                .or_else(|| e.as_str())
        })
        .collect();
    for expected in [
        "std::collections::HashMap",
        "std::collections::HashSet",
        "std::hash::RandomState",
        "std::time::Instant",
        "std::time::SystemTime",
        "rand::rngs::ThreadRng",
        "rand::rngs::OsRng",
        "rand_core::OsRng",
    ] {
        assert!(
            type_paths.contains(&expected),
            "clippy.toml must disallow {expected}"
        );
    }

    let methods = doc["disallowed-methods"]
        .as_array()
        .expect("disallowed-methods array");
    let method_paths: Vec<&str> = methods
        .iter()
        .filter_map(|e| {
            e.get("path")
                .and_then(toml::Value::as_str)
                .or_else(|| e.as_str())
        })
        .collect();
    for expected in [
        "rand::thread_rng",
        "rand::random",
        "rand::SeedableRng::from_entropy",
        "rand_core::SeedableRng::from_entropy",
        "rand::Rng::gen_bool",
        "rand::Rng::gen_range",
        "std::env::var",
        "std::env::var_os",
        "std::env::vars",
        "std::env::vars_os",
    ] {
        assert!(
            method_paths.contains(&expected),
            "clippy.toml must disallow {expected}"
        );
    }

    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for forbidden_root in ["clippy.toml", ".clippy.toml"] {
        assert!(
            !root_dir.join(forbidden_root).exists(),
            "workspace root must not define {forbidden_root} so wirestep-gui can use std::time::Instant"
        );
    }

    let core_lib_rs = include_str!("../src/lib.rs");
    assert!(
        core_lib_rs.contains("#![deny(clippy::float_arithmetic)]"),
        "wirestep-core/src/lib.rs must enable #![deny(clippy::float_arithmetic)]"
    );
    assert!(
        core_lib_rs.contains("missing_docs")
            && core_lib_rs.contains("clippy::print_stdout")
            && core_lib_rs.contains("clippy::print_stderr"),
        "wirestep-core/src/lib.rs must warn on missing_docs, print_stdout, and print_stderr"
    );

    let root_manifest =
        fs::read_to_string(root_dir.join("Cargo.toml")).expect("read workspace Cargo.toml");
    let root_doc: toml::Value = toml::from_str(&root_manifest).expect("valid workspace Cargo.toml");
    assert_eq!(
        root_doc["workspace"]["lints"]["rust"]["unsafe_code"].as_str(),
        Some("forbid"),
        "[workspace.lints.rust] must set unsafe_code = \"forbid\""
    );
    for (name, manifest) in [
        ("wirestep-core", include_str!("../Cargo.toml")),
        (
            "wirestep-cli",
            include_str!("../../wirestep-cli/Cargo.toml"),
        ),
        (
            "wirestep-gui",
            include_str!("../../wirestep-gui/Cargo.toml"),
        ),
    ] {
        let crate_doc: toml::Value = toml::from_str(manifest).expect("valid crate Cargo.toml");
        assert_eq!(
            crate_doc
                .get("lints")
                .and_then(|l| l.get("workspace"))
                .and_then(toml::Value::as_bool),
            Some(true),
            "{name}/Cargo.toml must inherit [lints] workspace = true"
        );
    }
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read src directory") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn match_raw_string_start(bytes: &[u8], i: usize) -> Option<(usize, usize)> {
    if i > 0 && is_ident_byte(bytes[i - 1]) {
        return None;
    }
    let r_pos = if bytes[i] == b'r' {
        i
    } else if i + 1 < bytes.len() && (bytes[i] == b'b' || bytes[i] == b'c') && bytes[i + 1] == b'r'
    {
        i + 1
    } else {
        return None;
    };
    let mut j = r_pos + 1;
    while j < bytes.len() && bytes[j] == b'#' {
        j += 1;
    }
    if j < bytes.len() && bytes[j] == b'"' {
        Some((j - (r_pos + 1), j + 1))
    } else {
        None
    }
}

fn strip_rust_comments_and_strings(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    let mut block_depth: usize = 0;
    let mut in_string = false;
    let mut raw_string_hashes: Option<usize> = None;

    while i < bytes.len() {
        if block_depth > 0 {
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                block_depth += 1;
                i += 2;
            } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                block_depth -= 1;
                out.push(' ');
                i += 2;
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }

        if let Some(hashes) = raw_string_hashes {
            if bytes[i] == b'"'
                && i + 1 + hashes <= bytes.len()
                && bytes[i + 1..i + 1 + hashes].iter().all(|&b| b == b'#')
            {
                raw_string_hashes = None;
                out.push(' ');
                i += 1 + hashes;
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }

        if in_string {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_string = false;
                out.push(' ');
            } else if bytes[i] == b'\n' {
                out.push('\n');
            }
            i += 1;
            continue;
        }

        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            block_depth = 1;
            i += 2;
            continue;
        }
        if i + 2 < bytes.len() && bytes[i] == b'\'' && bytes[i + 1] == b'"' && bytes[i + 2] == b'\''
        {
            out.push(' ');
            i += 3;
            continue;
        }
        if i + 3 < bytes.len()
            && bytes[i] == b'\''
            && bytes[i + 1] == b'\\'
            && bytes[i + 2] == b'"'
            && bytes[i + 3] == b'\''
        {
            out.push(' ');
            i += 4;
            continue;
        }
        if let Some((hashes, next_i)) = match_raw_string_start(bytes, i) {
            raw_string_hashes = Some(hashes);
            out.push(' ');
            i = next_i;
            continue;
        }
        if bytes[i] == b'"' {
            in_string = true;
            out.push(' ');
            i += 1;
            continue;
        }

        if bytes[i].is_ascii() {
            out.push(char::from(bytes[i]));
        } else {
            out.push(' ');
        }
        i += 1;
    }

    out
}

fn contains_token_at_ident_boundary(
    code: &str,
    token: &str,
    require_trailing_boundary: bool,
) -> bool {
    let bytes = code.as_bytes();
    let mut offset = 0;
    while let Some(pos) = code[offset..].find(token) {
        let start = offset + pos;
        let end = start + token.len();
        let leading_ok = start == 0 || !is_ident_byte(bytes[start - 1]);
        let trailing_ok =
            !require_trailing_boundary || end == bytes.len() || !is_ident_byte(bytes[end]);
        if leading_ok && trailing_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn find_forbidden_crate_ref(source: &str, crates: &[&'static str]) -> Option<&'static str> {
    let code = strip_rust_comments_and_strings(source);
    for &crate_name in crates {
        let use_pat = format!("use {crate_name}");
        let path_pat = format!("{crate_name}::");
        if contains_token_at_ident_boundary(&code, &use_pat, true)
            || contains_token_at_ident_boundary(&code, &path_pat, false)
        {
            return Some(crate_name);
        }
    }
    None
}

fn find_forbidden_format_import(source: &str) -> Option<&'static str> {
    find_forbidden_crate_ref(source, &["toml", "pcap_file", "csv"])
}

fn find_forbidden_ipnet_import(source: &str) -> Option<&'static str> {
    find_forbidden_crate_ref(source, &["ipnet"])
}

#[test]
fn non_boundary_core_modules_never_import_format_io_crates() {
    assert_eq!(
        find_forbidden_format_import("use toml::Value;\n"),
        Some("toml")
    );
    assert_eq!(
        find_forbidden_format_import("let _ = ::csv::Writer::from_writer(vec![]);\n"),
        Some("csv")
    );
    assert_eq!(
        find_forbidden_format_import(
            "let url = \"https://example.com\"; let _ = toml::from_str::<()>(url);\n"
        ),
        Some("toml")
    );
    assert_eq!(
        find_forbidden_format_import("// toml::Value mentioned in a comment\npub struct Node;\n"),
        None
    );
    assert_eq!(
        find_forbidden_format_import("/* toml::Value in block comment */\npub struct Node;\n"),
        None
    );
    assert_eq!(
        find_forbidden_format_import(
            "use toml_helper::Foo;\nlet _ = export_csv::write();\nlet _ = my_toml::parse();\n"
        ),
        None
    );
    assert_eq!(
        find_forbidden_format_import(
            "const DOC: &str = r#\"use toml::Value; csv::Reader\"#;\nconst RAW_BYTES: &[u8] = br##\"pcap_file::pcapng\"##;\n"
        ),
        None
    );
    assert_eq!(
        find_forbidden_format_import(
            "const DOC: &str = r#\"safe\"#; let _ = toml::from_str::<()>(DOC);\n"
        ),
        Some("toml")
    );
    assert_eq!(
        find_forbidden_ipnet_import("use ipnet::Ipv4Net;\n"),
        Some("ipnet")
    );
    assert_eq!(
        find_forbidden_ipnet_import(
            "// ipnet::Ipv4Net mentioned in a comment\npub struct Event;\n"
        ),
        None
    );
    assert_eq!(
        find_forbidden_ipnet_import("/* ipnet::Ipv4Net */\nlet _ = custom_ipnet::mask();\n"),
        None
    );

    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);
    assert!(
        !files.is_empty(),
        "wirestep-core/src must contain .rs files"
    );

    for file in files {
        let rel = file.strip_prefix(&src_dir).expect("under src/");
        let content = fs::read_to_string(&file).expect("read source file");

        let is_ipnet_forbidden_layer = rel == Path::new("ids.rs")
            || rel == Path::new("des.rs")
            || rel.starts_with("des")
            || rel == Path::new("proto.rs")
            || rel.starts_with("proto");
        if is_ipnet_forbidden_layer {
            if let Some(forbidden) = find_forbidden_ipnet_import(&content) {
                panic!(
                    "core kernel/codec module `src/{}` must not reference `{forbidden}`",
                    rel.display()
                );
            }
        }

        let is_boundary = rel == Path::new("scenario.rs")
            || rel.starts_with("scenario")
            || rel == Path::new("export.rs")
            || rel.starts_with("export");
        if is_boundary {
            continue;
        }
        if let Some(forbidden) = find_forbidden_format_import(&content) {
            panic!(
                "non-boundary module `src/{}` must not reference `{forbidden}` (Invariant 2)",
                rel.display()
            );
        }
    }
}

#[test]
fn etherparse_017_decodes_ethernet_arp_frame() {
    // 14 B Ethernet II (EtherType 0x0806) + 28 B ARP Request + 18 B padding = 60 B
    let mut frame = vec![0u8; 60];
    frame[0..6].copy_from_slice(&[0xff; 6]);
    frame[6..12].copy_from_slice(&[0x02, 0x00, 0x00, 0x00, 0x00, 0x01]);
    frame[12..14].copy_from_slice(&0x0806u16.to_be_bytes());
    frame[14..16].copy_from_slice(&1u16.to_be_bytes()); // HTYPE Ethernet
    frame[16..18].copy_from_slice(&0x0800u16.to_be_bytes()); // PTYPE IPv4
    frame[18] = 6; // HLEN
    frame[19] = 4; // PLEN
    frame[20..22].copy_from_slice(&1u16.to_be_bytes()); // OPER Request
    frame[22..28].copy_from_slice(&[0x02, 0x00, 0x00, 0x00, 0x00, 0x01]);
    frame[28..32].copy_from_slice(&[10, 0, 1, 2]);
    frame[38..42].copy_from_slice(&[10, 0, 1, 1]);

    let sliced = SlicedPacket::from_ethernet(&frame).expect("valid Ethernet+ARP");
    let Some(NetSlice::Arp(arp)) = sliced.net else {
        panic!("etherparse 0.17 must decode Ethernet+ARP into NetSlice::Arp");
    };
    assert_eq!(arp.sender_protocol_addr(), &[10, 0, 1, 2]);
    assert_eq!(arp.target_protocol_addr(), &[10, 0, 1, 1]);
}

#[test]
fn pcap_file_writes_nanosecond_pcapng_multi_interface_roundtrip() {
    let mut buf = Vec::new();
    {
        let mut writer = PcapNgWriter::with_endianness(&mut buf, Endianness::Little)
            .expect("write pcapng section header");
        for iface_name in ["host_a:eth0", "r1:eth0"] {
            let idb = InterfaceDescriptionBlock {
                linktype: DataLink::ETHERNET,
                snaplen: 0xFFFF,
                options: vec![
                    InterfaceDescriptionOption::IfName(Cow::Borrowed(iface_name)),
                    InterfaceDescriptionOption::IfTsResol(9), // 10^-9 s (nanoseconds)
                ],
            };
            writer.write_block(&idb.into_block()).expect("write IDB");
        }
        let payload = [0u8; 60];
        let epb = EnhancedPacketBlock {
            interface_id: 1,
            timestamp: Duration::from_nanos(1_000_123),
            original_len: 60,
            data: Cow::Borrowed(&payload),
            options: vec![
                EnhancedPacketOption::Flags(0x0000_0002), // outbound
                EnhancedPacketOption::Comment(Cow::Borrowed(
                    "fid=1 parent=none dg=1 qlen=0/16 qwait_us=0",
                )),
            ],
        };
        writer.write_block(&epb.into_block()).expect("write EPB");
        let isb = InterfaceStatisticsBlock {
            interface_id: 1,
            timestamp: 0,
            options: vec![
                // IETF PCAPNG semantics: IsbOsDrop = capture drops (0), IsbIfDrop = qdisc queue drops.
                InterfaceStatisticsOption::IsbOsDrop(0),
                InterfaceStatisticsOption::IsbIfDrop(2),
            ],
        };
        writer.write_block(&isb.into_block()).expect("write ISB");
    }

    let mut reader = PcapNgReader::new(Cursor::new(&buf)).expect("read back pcapng");
    let mut saw_epb = false;
    let mut saw_isb = false;
    while let Some(block) = reader.next_block() {
        match block.expect("valid pcapng block") {
            Block::EnhancedPacket(pkt) => {
                assert_eq!(pkt.interface_id, 1);
                assert_eq!(pkt.timestamp, Duration::from_nanos(1_000_123));
                assert_eq!(pkt.original_len, 60);
                assert!(pkt
                    .options
                    .iter()
                    .any(|o| matches!(o, EnhancedPacketOption::Comment(c) if c == "fid=1 parent=none dg=1 qlen=0/16 qwait_us=0")));
                saw_epb = true;
            }
            Block::InterfaceStatistics(isb) => {
                assert_eq!(isb.interface_id, 1);
                assert!(isb
                    .options
                    .iter()
                    .any(|o| matches!(o, InterfaceStatisticsOption::IsbOsDrop(0))));
                assert!(isb
                    .options
                    .iter()
                    .any(|o| matches!(o, InterfaceStatisticsOption::IsbIfDrop(2))));
                saw_isb = true;
            }
            _ => {}
        }
    }
    assert_eq!(reader.interfaces().len(), 2);
    assert!(reader.interfaces()[0]
        .options
        .iter()
        .any(|o| matches!(o, InterfaceDescriptionOption::IfName(n) if n == "host_a:eth0")));
    assert!(reader.interfaces()[1]
        .options
        .iter()
        .any(|o| matches!(o, InterfaceDescriptionOption::IfTsResol(9))));
    assert!(saw_epb);
    assert!(saw_isb);
}

#[test]
fn ipnet_handles_default_route_and_chacha8_is_deterministic() {
    let default_net: Ipv4Net = "0.0.0.0/0".parse().expect("parse 0.0.0.0/0");
    assert_eq!(default_net.prefix_len(), 0);
    assert!(default_net.contains(&Ipv4Addr::new(10, 0, 2, 2)));

    let mut a = ChaCha8Rng::seed_from_u64(42);
    let mut b = ChaCha8Rng::seed_from_u64(42);
    assert_eq!(a.next_u64(), b.next_u64());
    assert_eq!(a.next_u32(), b.next_u32());
}
