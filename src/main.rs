use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use contextguard::{
    analyze, default_config_path, default_history_path, demo_sessions, discover_paths, load_config,
    load_otel_sessions, load_sessions, markdown,
    storage::{AggregateRow, DatabaseStatus, HistoryRow, HistoryStore},
};
use std::{
    fs,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
    time::{Duration, UNIX_EPOCH},
};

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
    /// Import sessions or telemetry into a local SQLite history database.
    Import {
        paths: Vec<PathBuf>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long)]
        otlp: bool,
    },
    /// Show recently ingested sessions from local history.
    History {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
        #[arg(long, default_value = "terminal")]
        format: String,
    },
    /// Aggregate historical usage by project, provider, model, agent, or day.
    Stats {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, default_value = "project")]
        by: String,
        #[arg(long, default_value = "terminal")]
        format: String,
    },
    /// Show historical costs grouped by model.
    Costs {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, default_value = "terminal")]
        format: String,
    },
    /// Poll local session files and persist new or changed records.
    Watch {
        #[arg(long)]
        path: Vec<PathBuf>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long)]
        otlp: bool,
        #[arg(long, default_value_t = 5)]
        interval: u64,
        #[arg(long)]
        once: bool,
    },
    /// Inspect or export the local SQLite database.
    Db {
        #[command(subcommand)]
        command: DbCommands,
    },
    /// Generate shell completion scripts.
    Completions { shell: Shell },
    /// Detect known agent/configuration locations without reading private content.
    Agents {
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

#[derive(Subcommand)]
enum DbCommands {
    /// Show schema and record counts.
    Status {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, default_value = "terminal")]
        format: String,
    },
    /// Export stored session metadata as JSON.
    Export {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, default_value_t = 10000)]
        limit: u32,
    },
    /// Apply pending migrations and report the resulting schema.
    Migrate {
        #[arg(long)]
        db: Option<PathBuf>,
    },
    /// Verify SQLite integrity without changing data.
    Verify {
        #[arg(long)]
        db: Option<PathBuf>,
    },
    /// Create a non-destructive SQLite backup; destination must not exist.
    Backup {
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long)]
        destination: PathBuf,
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
        Commands::Import {
            paths,
            config,
            db,
            otlp,
        } => import_history(paths, config.as_deref(), db.as_deref(), otlp),
        Commands::History { db, limit, format } => show_history(db.as_deref(), limit, &format),
        Commands::Stats { db, by, format } => show_stats(db.as_deref(), &by, &format),
        Commands::Costs { db, format } => show_stats(db.as_deref(), "model", &format),
        Commands::Watch {
            path,
            config,
            db,
            otlp,
            interval,
            once,
        } => watch(path, config.as_deref(), db.as_deref(), otlp, interval, once),
        Commands::Db { command } => match command {
            DbCommands::Status { db, format } => db_status(db.as_deref(), &format),
            DbCommands::Export { db, limit } => show_history(db.as_deref(), limit, "json"),
            DbCommands::Migrate { db } => {
                let store = history_store(db.as_deref())?;
                println!("Database schema: {}", store.status()?.schema_version);
                Ok(ExitCode::SUCCESS)
            }
            DbCommands::Verify { db } => {
                let store = history_store(db.as_deref())?;
                store.verify()?;
                println!("Database integrity: ok");
                Ok(ExitCode::SUCCESS)
            }
            DbCommands::Backup { db, destination } => {
                let store = history_store(db.as_deref())?;
                store.backup(&destination)?;
                println!("Backup written to {}", destination.display());
                Ok(ExitCode::SUCCESS)
            }
        },
        Commands::Completions { shell } => {
            let mut command = Cli::command();
            generate(shell, &mut command, "contextguard", &mut std::io::stdout());
            Ok(ExitCode::SUCCESS)
        }
        Commands::Agents { format } => show_agents(&format),
        Commands::Demo { format, config } => {
            report(demo_sessions(), config.as_deref(), Some(&format))
        }
        Commands::Doctor { config } => doctor(config.as_deref()),
        Commands::Init { path } => init_config(path),
    }
}

#[derive(serde::Serialize)]
struct AgentDiscovery {
    agent: &'static str,
    status: &'static str,
    source: &'static str,
    detected_paths: Vec<String>,
    notes: &'static str,
}

fn show_agents(format: &str) -> Result<ExitCode> {
    let cwd = std::env::current_dir()?;
    let home = dirs::home_dir();
    let known = |relative: &str| -> Vec<String> {
        let mut paths = Vec::new();
        let project = cwd.join(relative);
        if project.exists() {
            paths.push(project.display().to_string());
        }
        if let Some(home) = &home {
            let path = home.join(relative);
            if path.exists() && !paths.contains(&path.display().to_string()) {
                paths.push(path.display().to_string());
            }
        }
        paths
    };
    let agents = vec![
        AgentDiscovery {
            agent: "ContextGuard JSON",
            status: "stable",
            source: "normalized local sessions",
            detected_paths: known(".contextguard/sessions"),
            notes: "Analyze with scan or import.",
        },
        AgentDiscovery {
            agent: "Gemini CLI",
            status: "partial",
            source: "documented OpenTelemetry local file",
            detected_paths: known(".gemini/telemetry.log"),
            notes:
                "Enable local telemetry explicitly; ContextGuard does not modify Gemini settings.",
        },
        AgentDiscovery {
            agent: "Claude Code",
            status: "experimental",
            source: "no stable third-party source detected",
            detected_paths: known(".claude"),
            notes: "Directory presence is not treated as session compatibility.",
        },
        AgentDiscovery {
            agent: "OpenAI Codex CLI",
            status: "research",
            source: "no stable third-party export detected",
            detected_paths: Vec::new(),
            notes: "Use an explicit supported export when available.",
        },
        AgentDiscovery {
            agent: "Cline / Cursor",
            status: "research",
            source: "private or editor-managed storage",
            detected_paths: Vec::new(),
            notes: "No private storage is scanned automatically.",
        },
    ];
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&agents)?);
    } else {
        for agent in agents {
            println!(
                "{:<18} {:<12} {}",
                agent.agent,
                agent.status,
                if agent.detected_paths.is_empty() {
                    "no known path detected".into()
                } else {
                    agent.detected_paths.join(", ")
                }
            );
            println!("  {}", agent.notes);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn db_status(db_path: Option<&Path>, format: &str) -> Result<ExitCode> {
    let store = history_store(db_path)?;
    let status: DatabaseStatus = store.status()?;
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&status)?);
    } else {
        println!(
            "ContextGuard database\n  schema: {}\n  sessions: {}\n  tracked files: {}",
            status.schema_version, status.sessions, status.tracked_files
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn history_store(path: Option<&Path>) -> Result<HistoryStore> {
    let path = path
        .map(PathBuf::from)
        .or_else(default_history_path)
        .context("cannot determine local history path; pass --db FILE")?;
    HistoryStore::open(&path)
}

fn import_history(
    paths: Vec<PathBuf>,
    config_path: Option<&Path>,
    db_path: Option<&Path>,
    otlp: bool,
) -> Result<ExitCode> {
    if paths.is_empty() {
        anyhow::bail!("import requires at least one session or telemetry path")
    }
    let sessions = if otlp {
        load_otel_sessions(&paths)?
    } else {
        load_sessions(&paths)?
    };
    let config = load_config(config_path)?;
    let report = analyze(sessions, &config);
    let mut store = history_store(db_path)?;
    let count = store.ingest(&report)?;
    println!("Imported {count} session record(s) into history.");
    Ok(ExitCode::SUCCESS)
}

fn show_history(db_path: Option<&Path>, limit: u32, format: &str) -> Result<ExitCode> {
    let store = history_store(db_path)?;
    let rows = store.history(limit)?;
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&rows)?);
    } else {
        print_history(&rows);
    }
    Ok(ExitCode::SUCCESS)
}

fn show_stats(db_path: Option<&Path>, by: &str, format: &str) -> Result<ExitCode> {
    let store = history_store(db_path)?;
    let rows = store.aggregates(by)?;
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&rows)?);
    } else {
        print_aggregates(&rows, by);
    }
    Ok(ExitCode::SUCCESS)
}

fn watch(
    paths: Vec<PathBuf>,
    config_path: Option<&Path>,
    db_path: Option<&Path>,
    otlp: bool,
    interval: u64,
    once: bool,
) -> Result<ExitCode> {
    let paths = if paths.is_empty() {
        vec![std::env::current_dir()?.join(".contextguard/sessions")]
    } else {
        paths
    };
    let config = load_config(config_path)?;
    let mut store = history_store(db_path)?;
    println!("Watching {} path(s); press Ctrl-C to stop.", paths.len());
    loop {
        let imported = watch_once(&paths, &config, &mut store, otlp)?;
        if imported > 0 {
            println!("Imported {imported} changed session file(s).");
        }
        if once {
            break;
        }
        thread::sleep(Duration::from_secs(interval.max(1)));
    }
    Ok(ExitCode::SUCCESS)
}

fn watch_once(
    paths: &[PathBuf],
    config: &contextguard::Config,
    store: &mut HistoryStore,
    otlp: bool,
) -> Result<usize> {
    let mut imported = 0;
    for file in input_files(paths)? {
        let metadata = match fs::metadata(&file) {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        let modified_ns = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        if otlp
            && matches!(
                file.extension().and_then(|extension| extension.to_str()),
                Some("jsonl" | "log")
            )
        {
            if ingest_otel_jsonl_incremental(&file, config, store)? {
                imported += 1;
            }
            store.mark_file_ingested(&file, metadata.len(), modified_ns)?;
            continue;
        }
        if !store.file_changed(&file, metadata.len(), modified_ns)? {
            continue;
        }
        let loaded = if otlp {
            load_otel_sessions(std::slice::from_ref(&file))
        } else {
            load_sessions(std::slice::from_ref(&file))
        };
        match loaded {
            Ok(sessions) => {
                let report = analyze(sessions, config);
                store.ingest(&report)?;
                store.mark_file_ingested(&file, metadata.len(), modified_ns)?;
                imported += 1;
            }
            Err(error) => eprintln!(
                "contextguard: waiting for complete file {} ({error:#})",
                file.display()
            ),
        }
    }
    Ok(imported)
}

const MAX_JSONL_RECORD_BYTES: usize = 4 * 1024 * 1024;

fn ingest_otel_jsonl_incremental(
    path: &Path,
    config: &contextguard::Config,
    store: &mut HistoryStore,
) -> Result<bool> {
    let metadata = fs::metadata(path)?;
    let mut state = store.offset(path)?;
    if metadata.len() < state.byte_offset {
        state.byte_offset = 0;
        state.pending.clear();
        state.fingerprint.clear();
    }
    let current_anchor = file_anchor(path, state.byte_offset)?;
    let prefix_changed = !state.fingerprint.is_empty() && state.fingerprint != current_anchor;
    let pending_changed = !state.pending.is_empty()
        && !pending_matches_file(path, state.byte_offset, &state.pending)?;
    if prefix_changed || pending_changed {
        state.byte_offset = 0;
        state.pending.clear();
        state.fingerprint.clear();
    }
    let event_identity = file_identity(path, metadata.len())?;
    let mut file = File::open(path)?;
    let read_offset = state.byte_offset + state.pending.len() as u64;
    file.seek(SeekFrom::Start(read_offset))?;
    let mut appended = Vec::new();
    file.read_to_end(&mut appended)?;
    if appended.is_empty() && state.pending.is_empty() {
        return Ok(false);
    }
    let mut combined = state.pending.into_bytes();
    combined.extend_from_slice(&appended);
    let file_end = metadata.len();
    let original_offset = state.byte_offset;
    let mut consumed = 0usize;
    let mut imported = false;
    let mut pending = String::new();
    for segment in combined.split_inclusive(|byte| *byte == b'\n') {
        if !segment.ends_with(b"\n") {
            pending = String::from_utf8_lossy(segment).into_owned();
            break;
        }
        let line_start = original_offset + consumed as u64;
        consumed += segment.len();
        let line = segment.strip_suffix(b"\n").unwrap_or(segment);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        if line.len() > MAX_JSONL_RECORD_BYTES {
            eprintln!(
                "contextguard: skipped oversized telemetry record in {}",
                path.display()
            );
            continue;
        }
        let text = String::from_utf8_lossy(line);
        let event_source = format!("{}#{}#{}", path.display(), event_identity, line_start);
        match contextguard::load_otel_text(&text, &event_source) {
            Ok(mut sessions) => {
                for session in &mut sessions {
                    session.id = format!("{}@{}@{}", session.id, event_identity, line_start);
                    session.source = event_source.clone();
                }
                let report = analyze(sessions, config);
                store.ingest(&report)?;
                imported = true;
            }
            Err(_) => eprintln!(
                "contextguard: skipped malformed telemetry record in {}",
                path.display()
            ),
        }
    }
    if pending.len() > MAX_JSONL_RECORD_BYTES {
        eprintln!(
            "contextguard: discarded oversized incomplete telemetry record in {}",
            path.display()
        );
        pending.clear();
    }
    let new_offset = file_end.saturating_sub(pending.len() as u64);
    let new_fingerprint = file_anchor(path, new_offset)?;
    store.save_offset(path, new_offset, &pending, &new_fingerprint)?;
    Ok(imported)
}

fn file_anchor(path: &Path, offset: u64) -> Result<String> {
    use std::hash::{Hash, Hasher};
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    let prefix_len = offset.min(128) as usize;
    let mut prefix = vec![0_u8; prefix_len];
    file.read_exact(&mut prefix)?;
    bytes.extend_from_slice(&prefix);
    if offset > 128 {
        file.seek(SeekFrom::Start(offset - 128))?;
        let mut tail = vec![0_u8; 128];
        file.read_exact(&mut tail)?;
        bytes.extend_from_slice(&tail);
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    offset.hash(&mut hasher);
    bytes.hash(&mut hasher);
    Ok(format!("{offset}:{:016x}", hasher.finish()))
}

fn file_identity(path: &Path, size: u64) -> Result<String> {
    use std::hash::{Hash, Hasher};
    let mut file = File::open(path)?;
    let mut bytes = vec![0_u8; size.min(256) as usize];
    file.read_exact(&mut bytes)?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    size.hash(&mut hasher);
    bytes.hash(&mut hasher);
    Ok(format!("{size}:{:016x}", hasher.finish()))
}

fn pending_matches_file(path: &Path, offset: u64, pending: &str) -> Result<bool> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = vec![0_u8; pending.len()];
    let read = file.read(&mut bytes)?;
    Ok(read == pending.len() && bytes == pending.as_bytes())
}

fn input_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() {
            files.push(path.clone());
            continue;
        }
        if !path.is_dir() {
            continue;
        }
        for entry in fs::read_dir(path)
            .with_context(|| format!("reading watch directory {}", path.display()))?
        {
            let file = entry?.path();
            if matches!(
                file.extension().and_then(|extension| extension.to_str()),
                Some("json" | "jsonl" | "log")
            ) {
                files.push(file);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn print_history(rows: &[HistoryRow]) {
    println!("History ({})\n", rows.len());
    println!(
        "{:<24} {:<16} {:<18} {:>12} {:>12} {:>10}",
        "Started", "Agent", "Model", "Input", "Output", "Cost"
    );
    for row in rows {
        println!(
            "{:<24} {:<16} {:<18} {:>12} {:>12} {:>10}",
            row.started_at,
            row.agent,
            row.model,
            row.input_tokens,
            row.output_tokens,
            if row.priced {
                format!("${:.4}", row.cost_usd)
            } else {
                "unknown".into()
            }
        );
    }
}

fn print_aggregates(rows: &[AggregateRow], dimension: &str) {
    println!("Usage by {dimension}\n");
    println!(
        "{:<28} {:>10} {:>14} {:>14} {:>12}",
        dimension, "Sessions", "Input", "Output", "Cost"
    );
    for row in rows {
        println!(
            "{:<28} {:>10} {:>14} {:>14} {:>12}",
            row.key,
            row.sessions,
            row.input_tokens,
            row.output_tokens,
            format!("${:.4}", row.cost_usd)
        );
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
        let cost = if r.cost.priced && r.cost.usage_complete {
            format!("${:.4}", r.cost.total_usd)
        } else if r.cost.priced {
            format!("partial ${:.4}", r.cost.total_usd)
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
    let config = "# ContextGuard configuration\nschema_version = 1\ntimezone = \"UTC\"\npricing_catalog_version = \"local-1\"\n\n# Prices are transparent local estimates in USD per million tokens.\n[[prices]]\nprovider = \"openai-compatible\"\nmodel = \"demo-coder\"\ninput_per_million = 1.00\noutput_per_million = 3.00\ncached_input_per_million = 0.10\nsource = \"manual local catalog\"\n\n[budget]\nwarning_percent = 80\n# session_usd = 1.00\n# daily_usd = 10.00\n# weekly_usd = 50.00\n# monthly_usd = 200.00\n";
    fs::write(&path, config).with_context(|| format!("writing {}", path.display()))?;
    println!("Wrote {}", path.display());
    Ok(ExitCode::SUCCESS)
}
