use rusqlite::Connection;
use std::{
    env, fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_contextguard"))
}
fn tempdir() -> std::path::PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = env::temp_dir().join(format!("contextguard-test-{suffix}"));
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn demo_supports_json_output_without_network_or_models() {
    let output = command()
        .args(["demo", "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"schema_version\": 1"));
    assert!(stdout.contains("synthetic demo data"));
}

#[test]
fn malformed_session_is_a_clear_error() {
    let dir = tempdir();
    let file = dir.join("broken.json");
    fs::write(&file, "{ definitely not json").unwrap();
    let output = command()
        .args(["analyze", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("parsing session"));
}

#[test]
fn init_refuses_to_overwrite() {
    let dir = tempdir();
    let file = dir.join("config.toml");
    fs::write(&file, "schema_version = 1\n").unwrap();
    let output = command()
        .args(["init", "--path", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("refusing to overwrite"));
}

#[test]
fn otlp_adapter_aggregates_genai_usage_without_prompt_content() {
    let dir = tempdir();
    let file = dir.join("traces.json");
    fs::write(&file, r#"{
      "resourceSpans": [{
        "resource": {"attributes": [{"key":"service.name","value":{"stringValue":"fixture-agent"}}]},
        "scopeSpans": [{"spans": [
          {"traceId":"trace-1","startTimeUnixNano":"123","attributes":[
            {"key":"gen_ai.system","value":{"stringValue":"fixture-provider"}},
            {"key":"gen_ai.request.model","value":{"stringValue":"fixture-model"}},
            {"key":"gen_ai.conversation.id","value":{"stringValue":"session-1"}},
            {"key":"gen_ai.usage.input_tokens","value":{"intValue":"100"}},
            {"key":"gen_ai.usage.output_tokens","value":{"intValue":"25"}},
            {"key":"prompt.secret","value":{"stringValue":"must not appear"}}
          ]}
        ]}]
      }]
    }"#).unwrap();
    let output = command()
        .args(["otlp", file.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"input_tokens\": 100"));
    assert!(stdout.contains("\"output_tokens\": 25"));
    assert!(stdout.contains("incomplete-usage"));
    assert!(!stdout.contains("must not appear"));
}

#[test]
fn import_is_idempotent_and_stats_are_queryable() {
    let dir = tempdir();
    let file = dir.join("session.json");
    let db = dir.join("history.db");
    fs::write(&file, r#"{"id":"session-1","agent":"fixture","provider":"provider-a","model":"model-a","started_at":"2026-01-15T09:00:00Z","context_window":1000,"usage":{"input_tokens":100,"output_tokens":20,"cached_input_tokens":0,"reasoning_tokens":0,"measurement":"Exact"},"requests":1,"project":"project-a","source":"fixture"}"#).unwrap();
    for _ in 0..2 {
        let output = command()
            .args([
                "import",
                file.to_str().unwrap(),
                "--db",
                db.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
    }
    let output = command()
        .args(["history", "--db", db.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let history: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.as_array().unwrap().len(), 1);
    let output = command()
        .args([
            "stats",
            "--db",
            db.to_str().unwrap(),
            "--by",
            "project",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("project-a"));
}

#[test]
fn watch_once_ingests_explicit_files() {
    let dir = tempdir();
    let file = dir.join("session.json");
    let db = dir.join("history.db");
    fs::write(&file, r#"{"id":"watch-1","agent":"fixture","provider":"provider-a","model":"model-a","started_at":"2026-01-15T09:00:00Z","usage":{"input_tokens":10,"output_tokens":5,"measurement":"Exact"},"requests":1,"source":"watch-fixture"}"#).unwrap();
    let output = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--once",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("Imported 1 changed session file(s)."));
    let output = command()
        .args(["history", "--db", db.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    let history: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.as_array().unwrap().len(), 1);
}

#[test]
fn database_status_migrates_v1_schema() {
    let dir = tempdir();
    let db = dir.join("legacy.db");
    let connection = Connection::open(&db).unwrap();
    connection.execute_batch("CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); INSERT INTO schema_meta VALUES ('schema_version','1'); CREATE TABLE sessions (session_key TEXT PRIMARY KEY, session_id TEXT NOT NULL, agent TEXT NOT NULL, provider TEXT NOT NULL, model TEXT NOT NULL, project TEXT, started_at TEXT NOT NULL, input_tokens INTEGER NOT NULL, output_tokens INTEGER NOT NULL, cached_input_tokens INTEGER NOT NULL, cost_usd REAL NOT NULL, priced INTEGER NOT NULL, utilization_percent REAL, measurement TEXT NOT NULL, source TEXT NOT NULL, observed_at TEXT NOT NULL); CREATE TABLE ingest_files (path TEXT PRIMARY KEY, size INTEGER NOT NULL, modified_ns INTEGER NOT NULL);").unwrap();
    let output = command()
        .args([
            "db",
            "status",
            "--db",
            db.to_str().unwrap(),
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["schema_version"], 3);
}

#[test]
fn database_rejects_unsupported_future_schema() {
    let dir = tempdir();
    let db = dir.join("future.db");
    let connection = Connection::open(&db).unwrap();
    connection
        .execute_batch("CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); INSERT INTO schema_meta VALUES ('schema_version','99');")
        .unwrap();
    let output = command()
        .args(["db", "status", "--db", db.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("unsupported ContextGuard database schema version"));
}

#[test]
fn database_verify_and_backup_are_safe() {
    let dir = tempdir();
    let db = dir.join("history.db");
    let backup = dir.join("history-backup.db");
    let output = command()
        .args(["db", "status", "--db", db.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args(["db", "verify", "--db", db.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args([
            "db",
            "backup",
            "--db",
            db.to_str().unwrap(),
            "--destination",
            backup.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(backup.exists());
    let output = command()
        .args(["db", "verify", "--db", backup.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args([
            "db",
            "backup",
            "--db",
            db.to_str().unwrap(),
            "--destination",
            backup.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn incremental_otlp_watch_recovers_partial_final_line() {
    let dir = tempdir();
    let file = dir.join("telemetry.jsonl");
    let db = dir.join("history.db");
    let line = r#"{"spans":[{"traceId":"trace-1","spanId":"span-1","startTimeUnixNano":"123","attributes":[{"key":"gen_ai.system","value":{"stringValue":"fixture"}},{"key":"gen_ai.request.model","value":{"stringValue":"model"}},{"key":"gen_ai.usage.input_tokens","value":{"intValue":"10"}},{"key":"gen_ai.usage.output_tokens","value":{"intValue":"5"}}]}]}"#;
    fs::write(&file, line).unwrap();
    let first = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--otlp",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(first.status.success());
    use std::io::Write;
    let mut append = std::fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .unwrap();
    append.write_all(b"\n").unwrap();
    let second = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--otlp",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(second.status.success());
    let output = command()
        .args(["history", "--db", db.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    let history: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.as_array().unwrap().len(), 1);
}

#[test]
fn incremental_otlp_watch_handles_same_size_replacement_and_truncation() {
    let dir = tempdir();
    let file = dir.join("telemetry.jsonl");
    let db = dir.join("history.db");
    let base = r#"{"spans":[{"traceId":"TRACE","spanId":"span-1","startTimeUnixNano":"123","attributes":[{"key":"gen_ai.system","value":{"stringValue":"PROVIDER"}},{"key":"gen_ai.request.model","value":{"stringValue":"model"}},{"key":"gen_ai.usage.input_tokens","value":{"intValue":"10"}},{"key":"gen_ai.usage.output_tokens","value":{"intValue":"5"}}]}]}"#;
    let line = |trace: &str, provider: &str| {
        format!(
            "{}\n",
            base.replace("TRACE", trace).replace("PROVIDER", provider)
        )
    };
    let first = line("trace-1", "provider-a");
    let replacement = line("trace-2", "provider-b");
    assert_eq!(first.len(), replacement.len());
    fs::write(&file, first).unwrap();
    let output = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--otlp",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    fs::write(&file, replacement).unwrap();
    let output = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--otlp",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args(["history", "--db", db.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    let history: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.as_array().unwrap().len(), 2);

    fs::write(&file, line("trace-3", "provider-c")).unwrap();
    let output = command()
        .args([
            "watch",
            "--path",
            file.to_str().unwrap(),
            "--db",
            db.to_str().unwrap(),
            "--otlp",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args(["history", "--db", db.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    let history: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.as_array().unwrap().len(), 3);
}

#[test]
fn invalid_timezone_is_rejected_at_config_load() {
    let dir = tempdir();
    let config = dir.join("config.toml");
    fs::write(
        &config,
        "schema_version = 1\ntimezone = \"Not/A_Timezone\"\n",
    )
    .unwrap();
    let output = command()
        .args(["demo", "--config", config.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("unsupported timezone"));
}

#[test]
fn agents_discovery_is_machine_readable_and_non_recursive() {
    let output = command()
        .args(["agents", "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let agents: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(agents
        .as_array()
        .unwrap()
        .iter()
        .any(|agent| agent["agent"] == "Gemini CLI" && agent["status"] == "partial"));
}

#[test]
fn initialized_configuration_is_loadable() {
    let dir = tempdir();
    let config = dir.join("config.toml");
    let output = command()
        .args(["init", "--path", config.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = command()
        .args([
            "demo",
            "--config",
            config.to_str().unwrap(),
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("pricing_source"));
}
