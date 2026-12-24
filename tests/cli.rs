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
    assert!(!stdout.contains("must not appear"));
}
