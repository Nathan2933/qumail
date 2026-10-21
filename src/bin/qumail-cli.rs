//! QuMail command line.
//!
//! ```text
//! qumail-cli batch run <folder|file> --api http://localhost:8080 --out results/
//! qumail-cli wait --api http://localhost:8080 --timeout 120
//! ```

use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use qumail::batch::{self, BatchOptions};

#[derive(Parser)]
#[command(name = "qumail-cli", version, about = "QuMail command line tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run scenario files against a QuMail API.
    Batch {
        #[command(subcommand)]
        action: BatchAction,
    },
    /// Wait until GET /ready answers 200.
    Wait {
        #[arg(long, env = "QUMAIL_API", default_value = "http://localhost:8080")]
        api: String,
        #[arg(long, default_value_t = 120)]
        timeout: u64,
    },
}

#[derive(Subcommand)]
enum BatchAction {
    /// Run every *.json scenario in a folder (or one file) and write all results to --out.
    Run {
        path: PathBuf,
        #[arg(long, env = "QUMAIL_API", default_value = "http://localhost:8080")]
        api: String,
        #[arg(long, default_value = "results")]
        out: PathBuf,
        /// Fixed run id (default: random). Reusing one replays POSTs through Idempotency-Key.
        #[arg(long)]
        run_id: Option<String>,
        /// Seconds to wait for each job.
        #[arg(long, default_value_t = 300)]
        job_timeout: u64,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let code = match cli.command {
        Command::Batch { action: BatchAction::Run { path, api, out, run_id, job_timeout } } => {
            let mut opts = BatchOptions::new(api, out.clone());
            opts.run_id = run_id;
            opts.job_timeout = Duration::from_secs(job_timeout);
            match batch::run(&path, &opts).await {
                Ok(summary) => {
                    for s in &summary.scenarios {
                        println!(
                            "{}  {}",
                            if s["ok"] == true { "PASS" } else { "FAIL" },
                            s["name"].as_str().unwrap_or("")
                        );
                    }
                    println!(
                        "\n{} passed, {} failed. Results in {}",
                        summary.passed,
                        summary.failed,
                        out.display()
                    );
                    if summary.failed == 0 { 0 } else { 1 }
                }
                Err(e) => {
                    eprintln!("batch run failed: {:#}", e);
                    2
                }
            }
        }
        Command::Wait { api, timeout } => {
            let client = reqwest::Client::new();
            let deadline = Instant::now() + Duration::from_secs(timeout);
            let url = format!("{}/ready", api.trim_end_matches('/'));
            loop {
                match client.get(&url).send().await {
                    Ok(res) if res.status().is_success() => {
                        println!("ready: {}", url);
                        break 0;
                    }
                    _ if Instant::now() > deadline => {
                        eprintln!("{} was not ready within {}s", url, timeout);
                        break 1;
                    }
                    _ => tokio::time::sleep(Duration::from_millis(500)).await,
                }
            }
        }
    };
    std::process::exit(code);
}
