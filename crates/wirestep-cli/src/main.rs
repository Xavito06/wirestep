//! Headless CLI frontend for the `wirestep` discrete-event network simulator.

use std::fmt;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use clap::{Args, Parser, Subcommand};

/// Maximum PRNG seed representable as a signed 64-bit integer in TOML scenarios.
const MAX_TOML_SEED: u64 = i64::MAX.cast_unsigned();

/// Exit code returned by Phase 1 CLI stubs before Phase 2 simulation execution lands.
const EXIT_STUB_UNIMPLEMENTED: u8 = 2;

#[derive(Parser, Debug)]
#[command(
    name = "wirestep-cli",
    version = wirestep_core::CORE_VERSION,
    about = "wirestep headless discrete-event network simulator"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args, Debug)]
struct CommonArgs {
    /// Path to the scenario TOML file.
    scenario: PathBuf,
    /// Optional recorded command log (.toml) to replay.
    #[arg(long)]
    commands: Option<PathBuf>,
    /// Optional PRNG seed overriding the scenario file (TOML-compatible range `0..=i64::MAX`).
    #[arg(long, value_parser = clap::value_parser!(u64).range(..=MAX_TOML_SEED))]
    seed: Option<u64>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Execute a scenario and optionally export `.pcapng` and CSV traces.
    Run {
        #[command(flatten)]
        common: CommonArgs,
        /// Output `.pcapng` capture file path (captures all topology interfaces unless `--pcap-iface` is set).
        #[arg(long)]
        pcap_out: Option<PathBuf>,
        /// Optional `node:iface` filter for `.pcapng` capture (requires `--pcap-out`).
        #[arg(long, requires = "pcap_out", value_name = "NODE:IFACE")]
        pcap_iface: Option<PcapIface>,
        /// Directory where CSV metrics (`packets.csv`, `queue_series.csv`, `summary.csv`) will be written.
        #[arg(long)]
        csv_dir: Option<PathBuf>,
    },
    /// Benchmark simulation throughput without trace I/O (`NullSink`).
    Bench {
        #[command(flatten)]
        common: CommonArgs,
        /// Number of benchmark repetitions (must be >= 1).
        #[arg(long, default_value_t = NonZeroUsize::MIN)]
        repeats: NonZeroUsize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PcapIface {
    node: String,
    iface: String,
}

impl fmt::Display for PcapIface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.node, self.iface)
    }
}

impl FromStr for PcapIface {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let Some((node, iface)) = raw.split_once(':') else {
            return Err(format!(
                "expected `<node>:<iface>` (for example `host_a:eth0`), got `{raw}`"
            ));
        };
        if node.is_empty()
            || iface.is_empty()
            || iface.contains(':')
            || node.chars().any(char::is_whitespace)
            || iface.chars().any(char::is_whitespace)
        {
            return Err(format!(
                "expected `<node>:<iface>` with non-empty, whitespace-free components, got `{raw}`"
            ));
        }
        Ok(Self {
            node: node.to_owned(),
            iface: iface.to_owned(),
        })
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run {
            common:
                CommonArgs {
                    scenario,
                    commands,
                    seed,
                },
            pcap_out,
            pcap_iface,
            csv_dir,
        } => {
            let pcap_iface = pcap_iface.map(|iface| iface.to_string());
            eprintln!(
                "wirestep-cli v{}: `run` simulation execution lands in Phase 2 \
                 (scenario={}, commands={commands:?}, seed={seed:?}, \
                 pcap_out={pcap_out:?}, pcap_iface={pcap_iface:?}, csv_dir={csv_dir:?})",
                wirestep_core::CORE_VERSION,
                scenario.display(),
            );
        }
        Commands::Bench {
            common:
                CommonArgs {
                    scenario,
                    commands,
                    seed,
                },
            repeats,
        } => {
            eprintln!(
                "wirestep-cli v{}: `bench` simulation execution lands in Phase 2 \
                 (scenario={}, commands={commands:?}, seed={seed:?}, repeats={repeats})",
                wirestep_core::CORE_VERSION,
                scenario.display(),
            );
        }
    }

    ExitCode::from(EXIT_STUB_UNIMPLEMENTED)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::{Cli, PcapIface};

    #[test]
    fn verify_cli_definition() {
        Cli::command().debug_assert();
    }

    #[test]
    fn pcap_iface_parses_node_and_iface_components() {
        let parsed: PcapIface = "host_a:eth0".parse().expect("valid node:iface");
        assert_eq!(parsed.node, "host_a");
        assert_eq!(parsed.iface, "eth0");
        assert_eq!(parsed.to_string(), "host_a:eth0");
    }
}
