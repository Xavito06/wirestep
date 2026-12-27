//! Headless CLI frontend for the `wirestep` discrete-event network simulator.

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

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

#[derive(Subcommand, Debug)]
enum Commands {
    /// Execute a scenario and optionally export `.pcapng` and CSV traces.
    Run {
        /// Path to the scenario TOML file.
        scenario: PathBuf,
        /// Optional recorded command log (.toml) to replay.
        #[arg(long)]
        commands: Option<PathBuf>,
        /// Optional PRNG seed overriding the scenario file (TOML-compatible range `0..=i64::MAX`).
        #[arg(long, value_parser = clap::value_parser!(u64).range(..=i64::MAX.cast_unsigned()))]
        seed: Option<u64>,
        /// Output `.pcapng` capture file path (captures all topology interfaces unless `--pcap-iface` is set).
        #[arg(long)]
        pcap_out: Option<PathBuf>,
        /// Optional `node:iface` filter for `.pcapng` capture (requires `--pcap-out`).
        #[arg(long, requires = "pcap_out", value_name = "NODE:IFACE", value_parser = parse_pcap_iface)]
        pcap_iface: Option<String>,
        /// Directory where CSV metrics (`packets.csv`, `queue_series.csv`, `summary.csv`) will be written.
        #[arg(long)]
        csv_dir: Option<PathBuf>,
    },
    /// Benchmark simulation throughput without trace I/O (`NullSink`).
    Bench {
        /// Path to the scenario TOML file.
        scenario: PathBuf,
        /// Optional recorded command log (.toml) to replay.
        #[arg(long)]
        commands: Option<PathBuf>,
        /// Optional PRNG seed overriding the scenario file (TOML-compatible range `0..=i64::MAX`).
        #[arg(long, value_parser = clap::value_parser!(u64).range(..=i64::MAX.cast_unsigned()))]
        seed: Option<u64>,
        /// Number of benchmark repetitions (must be >= 1).
        #[arg(long, default_value_t = NonZeroUsize::MIN)]
        repeats: NonZeroUsize,
    },
}

fn parse_pcap_iface(raw: &str) -> Result<String, String> {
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
    Ok(raw.to_owned())
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run {
            scenario,
            commands,
            seed,
            pcap_out,
            pcap_iface,
            csv_dir,
        } => {
            eprintln!(
                "wirestep-cli v{}: `run` simulation execution lands in Phase 2 \
                 (scenario={}, commands={commands:?}, seed={seed:?}, \
                 pcap_out={pcap_out:?}, pcap_iface={pcap_iface:?}, csv_dir={csv_dir:?})",
                wirestep_core::CORE_VERSION,
                scenario.display(),
            );
        }
        Commands::Bench {
            scenario,
            commands,
            seed,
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

    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn verify_cli_definition() {
        Cli::command().debug_assert();
    }
}
