use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use contextguard::{
    analyze, default_config_path, demo_sessions, discover_paths, load_config, load_otel_sessions,
    load_sessions, markdown,
};
use std::{fs, path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "contextguard",
    version,
    about = "Understand and control your AI coding context.",
    long_about = "Local-first observability for token usage, context windows, costs and budget diagnostics. No model or API key required."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Discover local session files and analyze them.
    Scan {
        #[arg(long)]
        path: Vec<PathBuf>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        format: Option<String>,
    },
    /// Analyze explicit JSON session files or directories.
    Analyze {
        paths: Vec<PathBuf>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        format: Option<String>,
    },
    /// Analyze OTLP JSON or newline-delimited JSON spans using GenAI attributes.
    Otlp {
        paths: Vec<PathBuf>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long, default_value = "terminal")]
        format: String,
    },
    /// Run a deterministic fictional session and show the full report.
    Demo {
        #[arg(long, default_value = "terminal")]
        format: String,
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Check configuration and available discovery paths.
    Doctor {
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Write a commented starter configuration.
    Init {
        #[arg(long)]
        path: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("contextguard: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Scan {
            path,
            config,
            format,
        } => {
            let paths = if path.is_empty() {
                discover_paths(std::env::current_dir().ok().as_deref())
            } else {
                path
            };
            report(load_sessions(&paths)?, config.as_deref(), format.as_deref())
        }
        Commands::Analyze {
            paths,
            config,
            format,
        } => {
            if paths.is_empty() {
                anyhow::bail!(
                    "analyze requires at least one JSON file or directory; try `contextguard demo`"
                )
            }
            report(load_sessions(&paths)?, config.as_deref(), format.as_deref())
        }
        Commands::Otlp {
            paths,
            config,
            format,
        } => {
            if paths.is_empty() {
                anyhow::bail!("otlp requires at least one JSON or JSONL export")
            }
            report(
                load_otel_sessions(&paths)?,
                config.as_deref(),
                Some(&format),
            )
        }
        Commands::Demo { format, config } => {
            report(demo_sessions(), config.as_deref(), Some(&format))
        }
        Commands::Doctor { config } => doctor(config.as_deref()),
        Commands::Init { path } => init_config(path),
    }
}

fn report(
    sessions: Vec<contextguard::Session>,
    config_path: Option<&std::path::Path>,
    format: Option<&str>,
) -> Result<ExitCode> {
    let config = load_config(config_path)?;
    let report = analyze(sessions, &config);
    match format.unwrap_or("terminal") {
        "json" => println!("{}", serde_json::to_string_pretty(&report)?),
        "markdown" | "md" => print!("{}", markdown(&report)),
        "terminal" => print_terminal(&report),
        other => anyhow::bail!("unknown format `{other}`; use terminal, json, or markdown"),
    }
    if report.diagnostics.iter().any(|d| d.severity == "error") {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn print_terminal(report: &contextguard::AnalysisReport) {
    println!("ContextGuard — AI coding context report\n");
    println!(
        "Sessions: {}  |  Input: {}  |  Output: {}  |  Cost: ${:.4}",
        report.sessions.len(),
        report.total_input_tokens,
        report.total_output_tokens,
        report.total_cost_usd
    );
    println!();
    for r in &report.sessions {
        let utilization = r
            .utilization_percent
            .map(|p| format!("{p:.1}% context"))
            .unwrap_or_else(|| "context unknown".into());
        let cost = if r.cost.priced {
            format!("${:.4}", r.cost.total_usd)
        } else {
            "cost unknown".into()
        };
        println!(
            "  {:<18} {:<18} {:>8} tokens  {:<16} {}",
            r.session.agent,
            r.session.model,
            r.session.usage.input_tokens + r.session.usage.output_tokens,
            utilization,
            cost
        );
        for d in &r.diagnostics {
            println!("    [{}] {}: {}", d.severity, d.code, d.message);
        }
    }
    for d in &report.diagnostics {
        println!("\n[{}] {}: {}", d.severity, d.code, d.message);
    }
}

fn doctor(config_path: Option<&std::path::Path>) -> Result<ExitCode> {
    let config = load_config(config_path)?;
    println!(
        "ContextGuard doctor\n  configuration: valid (schema {})",
        config.schema_version
    );
    for p in discover_paths(std::env::current_dir().ok().as_deref()) {
        println!(
            "  {} {}",
            if p.exists() { "found" } else { "-" },
            p.display()
        );
    }
    println!("\nNo files are modified. No network access is used.");
    Ok(ExitCode::SUCCESS)
}

fn init_config(path: Option<PathBuf>) -> Result<ExitCode> {
    let path = path
        .or_else(default_config_path)
        .context("cannot determine config directory; pass --path")?;
    if path.exists() {
        anyhow::bail!("refusing to overwrite existing config: {}", path.display())
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let config = "# ContextGuard configuration\nschema_version = 1\n\n# Prices are transparent local estimates in USD per million tokens.\n[[prices]]\nprovider = \"openai-compatible\"\nmodel = \"demo-coder\"\ninput_per_million = 1.00\noutput_per_million = 3.00\ncached_input_per_million = 0.10\n\n[budget]\nwarning_percent = 80\n# session_usd = 1.00\n";
    fs::write(&path, config).with_context(|| format!("writing {}", path.display()))?;
    println!("Wrote {}", path.display());
    Ok(ExitCode::SUCCESS)
}
