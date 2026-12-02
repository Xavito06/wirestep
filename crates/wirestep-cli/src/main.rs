#![forbid(unsafe_code)]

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
    /// Execute a scenario and optionally export PCAP and CSV traces.
    Run {
        /// Path to the scenario TOML file.
        scenario: PathBuf,
        /// Optional recorded command log (.toml) to replay.
        #[arg(long)]
        commands: Option<PathBuf>,
        /// Optional PRNG seed overriding the scenario file.
        #[arg(long)]
        seed: Option<u64>,
        /// Link identifier to capture into a PCAP file (requires --pcap-out).
        #[arg(long, requires = "pcap_out")]
        pcap_link: Option<String>,
        /// Output PCAP file path (requires --pcap-link).
        #[arg(long, requires = "pcap_link")]
        pcap_out: Option<PathBuf>,
        /// Directory where CSV metrics (packets, queue_series, summary) will be written.
        #[arg(long)]
        csv_dir: Option<PathBuf>,
    },
    /// Benchmark simulation throughput without trace I/O (NullSink).
    Bench {
        /// Path to the scenario TOML file.
        scenario: PathBuf,
        /// Optional recorded command log (.toml) to replay.
        #[arg(long)]
        commands: Option<PathBuf>,
        /// Optional PRNG seed overriding the scenario file.
        #[arg(long)]
        seed: Option<u64>,
        /// Number of benchmark repetitions.
        #[arg(long, default_value_t = 1)]
        repeats: usize,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run {
            scenario,
            commands,
            seed,
            pcap_link,
            pcap_out,
            csv_dir,
        } => {
            eprintln!(
                "wirestep-cli v{}: `run` simulation execution lands in Phase 2 \
                 (scenario={}, commands={commands:?}, seed={seed:?}, \
                 pcap_link={pcap_link:?}, pcap_out={pcap_out:?}, csv_dir={csv_dir:?})",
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
