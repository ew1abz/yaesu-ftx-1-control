mod app;
mod config;
mod tui;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Context;

use ftx1::Radio;

struct Args {
    config_path: Option<PathBuf>,
    mock: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut iter = std::env::args().skip(1);
    let mut config_path = None;
    let mut mock = false;
    while let Some(a) = iter.next() {
        match a.as_str() {
            "--config" | "-c" => {
                config_path = Some(iter.next().ok_or("--config requires a path")?.into());
            }
            "--mock" => {
                mock = true;
            }
            "-h" | "--help" => {
                println!("Usage: ftx1-ctl [--config <path>] [--mock]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args { config_path, mock })
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> anyhow::Result<()> {
    let args = parse_args().map_err(anyhow::Error::msg)?;
    let path = match args.config_path {
        Some(p) => p,
        None => config::default_path()?,
    };

    let (cfg, created) = config::load_or_create(&path)?;
    if created {
        eprintln!("created starter config at {}", path.display());
    }

    let radio = if args.mock {
        eprintln!("--mock: running without an FTX-1; all radio ops are no-ops");
        Radio::mock()
    } else {
        eprintln!("opening {} @ {}", cfg.port, cfg.baud);
        Radio::open(&cfg.port, cfg.baud)
            .await
            .with_context(|| format!("opening serial port {}", cfg.port))?
    };
    // Seed the radio with the configured base frequency so the user has a
    // known starting point regardless of where the radio knob was left.
    radio.set_freq(cfg.base_hz).await?;

    app::run(cfg, radio, path, args.mock).await
}
