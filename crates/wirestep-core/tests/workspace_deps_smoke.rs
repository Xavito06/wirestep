use std::io::Cursor;
use std::net::Ipv4Addr;
use std::path::Path;
use std::time::Duration;

use etherparse::{NetSlice, SlicedPacket};
use ipnet::Ipv4Net;
use pcap_file::pcap::{PcapHeader, PcapPacket, PcapReader, PcapWriter};
use pcap_file::{DataLink, TsResolution};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

#[test]
fn core_version_is_exposed() {
    assert_eq!(wirestep_core::CORE_VERSION, "0.1.0");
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

    for forbidden in ["clap", "eframe", "egui", "egui_plot", "rfd", "etherparse"] {
        assert!(
            !deps.contains_key(forbidden),
            "wirestep-core [dependencies] must not contain {forbidden}"
        );
    }
    assert!(
        dev_deps.contains_key("etherparse"),
        "etherparse oracle must be in [dev-dependencies]"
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
        "std::time::Instant",
        "std::time::SystemTime",
        "rand::rngs::ThreadRng",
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
fn pcap_file_writes_nanosecond_ethernet_header_roundtrip() {
    let header = PcapHeader {
        datalink: DataLink::ETHERNET,
        ts_resolution: TsResolution::NanoSecond,
        ..PcapHeader::default()
    };
    let mut buf = Vec::new();
    {
        let mut writer = PcapWriter::with_header(&mut buf, header).expect("write header");
        let payload = [0u8; 60];
        let pkt = PcapPacket::new(Duration::from_nanos(1_000_123), 60, &payload[..]);
        writer.write_packet(&pkt).expect("write packet");
    }
    let mut reader = PcapReader::new(Cursor::new(&buf)).expect("read back pcap");
    assert_eq!(reader.header().datalink, DataLink::ETHERNET);
    assert_eq!(reader.header().ts_resolution, TsResolution::NanoSecond);
    let read_pkt = reader
        .next_packet()
        .expect("one packet")
        .expect("valid packet");
    assert_eq!(read_pkt.timestamp, Duration::from_nanos(1_000_123));
    assert_eq!(read_pkt.orig_len, 60);
}

#[test]
fn ipnet_handles_default_route_and_chacha8_is_deterministic() {
    let default_net: Ipv4Net = "0.0.0.0/0".parse().expect("parse 0.0.0.0/0");
    assert_eq!(default_net.prefix_len(), 0);
    assert!(default_net.contains(&Ipv4Addr::new(10, 0, 2, 2)));

    let mut a = ChaCha8Rng::seed_from_u64(42);
    let mut b = ChaCha8Rng::seed_from_u64(42);
    assert_eq!(a.next_u64(), b.next_u64());
}
