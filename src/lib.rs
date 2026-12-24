use anyhow::{Context, Result};
use chrono::{DateTime, Datelike};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub mod storage;

const MAX_INPUT_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum Measurement {
    Exact,
    Estimated,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cached_input_tokens: u64,
    #[serde(default)]
    pub reasoning_tokens: u64,
    #[serde(default = "default_true")]
    pub input_tokens_known: bool,
    #[serde(default = "default_true")]
    pub output_tokens_known: bool,
    #[serde(default = "default_false")]
    pub cached_input_tokens_known: bool,
    pub measurement: Measurement,
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

impl Default for Usage {
    fn default() -> Self {
        Self {
            input_tokens: 0,
            output_tokens: 0,
            cached_input_tokens: 0,
            reasoning_tokens: 0,
            input_tokens_known: true,
            output_tokens_known: true,
            cached_input_tokens_known: false,
            measurement: Measurement::Unknown,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub agent: String,
    pub provider: String,
    pub model: String,
    pub started_at: String,
    #[serde(default)]
    pub ended_at: Option<String>,
    #[serde(default)]
    pub context_window: Option<u64>,
    pub usage: Usage,
    #[serde(default)]
    pub requests: u64,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Price {
    pub provider: String,
    pub model: String,
    pub input_per_million: f64,
    pub output_per_million: f64,
    #[serde(default)]
    pub cached_input_per_million: Option<f64>,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    #[serde(default)]
    pub daily_usd: Option<f64>,
    #[serde(default)]
    pub monthly_usd: Option<f64>,
    #[serde(default)]
    pub weekly_usd: Option<f64>,
    #[serde(default)]
    pub session_usd: Option<f64>,
    #[serde(default = "default_warning")]
    pub warning_percent: u8,
    #[serde(default)]
    pub provider_usd: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub model_usd: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub project_usd: std::collections::BTreeMap<String, f64>,
}

fn default_warning() -> u8 {
    80
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            daily_usd: None,
            monthly_usd: None,
            weekly_usd: None,
            session_usd: None,
            warning_percent: default_warning(),
            provider_usd: Default::default(),
            model_usd: Default::default(),
            project_usd: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub prices: Vec<Price>,
    #[serde(default)]
    pub budget: Budget,
    #[serde(default)]
    pub session_paths: Vec<PathBuf>,
    #[serde(default)]
    pub pricing_catalog_version: Option<String>,
    #[serde(default = "default_timezone")]
    pub timezone: String,
}

fn default_schema() -> u32 {
    1
}

fn default_timezone() -> String {
    "UTC".into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: default_schema(),
            prices: Vec::new(),
            budget: Budget::default(),
            session_paths: Vec::new(),
            pricing_catalog_version: None,
            timezone: default_timezone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostBreakdown {
    pub input_usd: f64,
    pub output_usd: f64,
    pub cached_input_usd: f64,
    pub total_usd: f64,
    pub priced: bool,
    pub usage_complete: bool,
    pub cost_microusd: i64,
    pub pricing_source: Option<String>,
    #[serde(default)]
    pub pricing_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: String,
    pub code: String,
    pub message: String,
    pub evidence: String,
    pub remediation: String,
    pub confirmed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionReport {
    pub session: Session,
    pub cost: CostBreakdown,
    pub utilization_percent: Option<f64>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub schema_version: u32,
    pub sessions: Vec<SessionReport>,
    pub total_cost_usd: f64,
    pub total_input_tokens: u64,
    pub total_output_tokens: u64,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn load_config(path: Option<&Path>) -> Result<Config> {
    let path = path.map(PathBuf::from).or_else(default_config_path);
    let Some(path) = path else {
        return Ok(Config::default());
    };
    if !path.exists() {
        return Ok(Config::default());
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("reading config {}", path.display()))?;
    let config: Config =
        toml::from_str(&text).with_context(|| format!("parsing config {}", path.display()))?;
    if config.schema_version != 1 {
        anyhow::bail!(
            "unsupported configuration schema version {}",
            config.schema_version
        )
    }
    config.timezone.parse::<Tz>().with_context(|| {
        format!(
            "unsupported timezone `{}`; use an IANA timezone such as `UTC` or `Europe/Madrid`",
            config.timezone
        )
    })?;
    Ok(config)
}

pub fn default_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("contextguard").join("config.toml"))
}

pub fn default_history_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|path| path.join("contextguard").join("history.db"))
}

pub fn load_sessions(paths: &[PathBuf]) -> Result<Vec<Session>> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() {
            files.push(path.clone());
        } else if path.is_dir() {
            for entry in
                fs::read_dir(path).with_context(|| format!("reading {}", path.display()))?
            {
                let entry = entry?;
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("json") {
                    files.push(p);
                }
            }
        }
    }
    let mut sessions = Vec::new();
    for file in files {
        let text = read_bounded_text(&file, "session")?;
        let mut session: Session = serde_json::from_str(&text)
            .with_context(|| format!("parsing session {}", file.display()))?;
        if session.source.is_empty() {
            session.source = file.display().to_string();
        }
        sessions.push(session);
    }
    Ok(sessions)
}

/// Load OpenTelemetry JSON exports containing GenAI span attributes.
///
/// The adapter accepts OTLP JSON documents and newline-delimited documents. It
/// only reads scalar metadata and usage attributes; prompt and tool payloads
/// are intentionally ignored.
pub fn load_otel_sessions(paths: &[PathBuf]) -> Result<Vec<Session>> {
    let mut sessions = Vec::new();
    for path in paths {
        let text = read_bounded_text(path, "OpenTelemetry export")?;
        let values = parse_json_documents(&text)
            .with_context(|| format!("parsing OpenTelemetry export {}", path.display()))?;
        for value in values {
            sessions.extend(otel_sessions_from_value(
                &value,
                &path.display().to_string(),
            ));
        }
    }
    Ok(sessions)
}

pub fn load_otel_text(text: &str, source: &str) -> Result<Vec<Session>> {
    let mut sessions = Vec::new();
    for value in parse_json_documents(text)? {
        sessions.extend(otel_sessions_from_value(&value, source));
    }
    Ok(sessions)
}

fn read_bounded_text(path: &Path, kind: &str) -> Result<String> {
    let size = fs::metadata(path)
        .with_context(|| format!("stat {kind} {}", path.display()))?
        .len();
    if size > MAX_INPUT_BYTES {
        anyhow::bail!(
            "refusing {kind} larger than {} MiB: {}",
            MAX_INPUT_BYTES / (1024 * 1024),
            path.display()
        )
    }
    fs::read_to_string(path).with_context(|| format!("reading {kind} {}", path.display()))
}

fn parse_json_documents(text: &str) -> Result<Vec<serde_json::Value>> {
    if let Ok(value) = serde_json::from_str(text) {
        return Ok(vec![value]);
    }
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).context("invalid JSON line"))
        .collect()
}

fn otel_sessions_from_value(value: &serde_json::Value, source: &str) -> Vec<Session> {
    let mut spans = Vec::new();
    if let Some(resource_spans) = value.get("resourceSpans").and_then(|v| v.as_array()) {
        for resource in resource_spans {
            let resource_attrs = attributes(
                resource
                    .pointer("/resource/attributes")
                    .unwrap_or(&serde_json::Value::Null),
            );
            let agent = resource_attrs
                .get("service.name")
                .cloned()
                .unwrap_or_else(|| "OpenTelemetry".into());
            if let Some(scopes) = resource.get("scopeSpans").and_then(|v| v.as_array()) {
                for scope in scopes {
                    if let Some(items) = scope.get("spans").and_then(|v| v.as_array()) {
                        for span in items {
                            spans.push((span, agent.clone(), resource_attrs.clone()));
                        }
                    }
                }
            }
        }
    } else if let Some(items) = value.get("spans").and_then(|v| v.as_array()) {
        for span in items {
            spans.push((
                span,
                "OpenTelemetry".into(),
                std::collections::BTreeMap::new(),
            ));
        }
    } else if value.get("attributes").is_some() {
        spans.push((
            value,
            "OpenTelemetry".into(),
            std::collections::BTreeMap::new(),
        ));
    }

    let mut grouped: std::collections::BTreeMap<String, Session> =
        std::collections::BTreeMap::new();
    for (span, default_agent, resource_attrs) in spans {
        let mut attrs = resource_attrs.clone();
        attrs.extend(attributes(
            span.get("attributes").unwrap_or(&serde_json::Value::Null),
        ));
        let model = attrs
            .get("gen_ai.request.model")
            .or_else(|| attrs.get("gen_ai.response.model"))
            .cloned()
            .unwrap_or_else(|| "unknown".into());
        let provider = attrs
            .get("gen_ai.system")
            .or_else(|| attrs.get("gen_ai.provider.name"))
            .cloned()
            .unwrap_or_else(|| "unknown".into());
        let agent = attrs
            .get("gen_ai.agent.name")
            .cloned()
            .unwrap_or(default_agent);
        let id = attrs
            .get("gen_ai.conversation.id")
            .or_else(|| attrs.get("session.id"))
            .cloned()
            .or_else(|| {
                span.get("traceId")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| {
                span.get("spanId")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_owned()
            });
        let key = format!("{agent}\u{1f}{provider}\u{1f}{model}\u{1f}{id}");
        let input = numeric_attr(&attrs, "gen_ai.usage.input_tokens");
        let output = numeric_attr(&attrs, "gen_ai.usage.output_tokens");
        let cached = numeric_attr(&attrs, "gen_ai.usage.cache_read.input_tokens")
            .or_else(|| numeric_attr(&attrs, "gen_ai.usage.cached_input_tokens"));
        let entry = grouped.entry(key).or_insert_with(|| Session {
            id,
            agent: agent.clone(),
            provider: provider.clone(),
            model: model.clone(),
            started_at: span
                .get("startTimeUnixNano")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .into(),
            ended_at: None,
            context_window: None,
            usage: Usage {
                input_tokens: 0,
                output_tokens: 0,
                cached_input_tokens: 0,
                reasoning_tokens: 0,
                input_tokens_known: false,
                output_tokens_known: false,
                cached_input_tokens_known: false,
                measurement: Measurement::Unknown,
            },
            requests: 0,
            project: resource_attrs.get("deployment.environment.name").cloned(),
            source: source.into(),
        });
        let first_span = entry.requests == 0;
        entry.requests += 1;
        if first_span {
            entry.usage.input_tokens_known = input.is_some();
            entry.usage.output_tokens_known = output.is_some();
            entry.usage.cached_input_tokens_known = cached.is_some();
        } else {
            entry.usage.input_tokens_known &= input.is_some();
            entry.usage.output_tokens_known &= output.is_some();
            entry.usage.cached_input_tokens_known &= cached.is_some();
        }
        entry.usage.input_tokens += input.unwrap_or(0);
        entry.usage.output_tokens += output.unwrap_or(0);
        entry.usage.cached_input_tokens += cached.unwrap_or(0);
        if input.is_some() || output.is_some() {
            entry.usage.measurement = Measurement::Exact;
        }
    }
    grouped.into_values().collect()
}

fn attributes(value: &serde_json::Value) -> std::collections::BTreeMap<String, String> {
    let mut result = std::collections::BTreeMap::new();
    let Some(items) = value.as_array() else {
        return result;
    };
    for item in items {
        let Some(key) = item.get("key").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(value) = item.get("value") else {
            continue;
        };
        let scalar = value
            .get("stringValue")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .or_else(|| {
                value
                    .get("intValue")
                    .and_then(|v| v.as_i64())
                    .map(|v| v.to_string())
            })
            .or_else(|| {
                value
                    .get("intValue")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned)
            })
            .or_else(|| {
                value
                    .get("doubleValue")
                    .and_then(|v| v.as_f64())
                    .map(|v| v.to_string())
            })
            .or_else(|| {
                value
                    .get("boolValue")
                    .and_then(|v| v.as_bool())
                    .map(|v| v.to_string())
            });
        if let Some(value) = scalar {
            result.insert(key.to_owned(), value);
        }
    }
    result
}

fn numeric_attr(attrs: &std::collections::BTreeMap<String, String>, key: &str) -> Option<u64> {
    attrs.get(key).and_then(|value| value.parse::<u64>().ok())
}

pub fn discover_paths(root: Option<&Path>) -> Vec<PathBuf> {
    let mut result = Vec::new();
    if let Some(root) = root {
        result.push(root.join(".contextguard/sessions"));
    }
    if let Some(home) = dirs::home_dir() {
        result.extend([
            home.join(".contextguard/sessions"),
            home.join(".gemini/telemetry"),
            home.join(".claude/sessions"),
        ]);
    }
    result
}

pub fn calculate_cost(session: &Session, price: Option<&Price>) -> CostBreakdown {
    let usage_complete = session.usage.input_tokens_known
        && session.usage.output_tokens_known
        && session.usage.cached_input_tokens_known;
    let Some(price) = price else {
        return CostBreakdown {
            input_usd: 0.0,
            output_usd: 0.0,
            cached_input_usd: 0.0,
            total_usd: 0.0,
            priced: false,
            usage_complete,
            cost_microusd: 0,
            pricing_source: None,
            pricing_error: None,
        };
    };
    let input_micros = session
        .usage
        .input_tokens_known
        .then(|| micros_for_tokens(session.usage.input_tokens, price.input_per_million))
        .flatten()
        .unwrap_or(0);
    let output_micros = session
        .usage
        .output_tokens_known
        .then(|| micros_for_tokens(session.usage.output_tokens, price.output_per_million))
        .flatten()
        .unwrap_or(0);
    let cached_rate = price
        .cached_input_per_million
        .unwrap_or(price.input_per_million);
    let cached_micros = session
        .usage
        .cached_input_tokens_known
        .then(|| micros_for_tokens(session.usage.cached_input_tokens, cached_rate))
        .flatten()
        .unwrap_or(0);
    let arithmetic_valid = (!session.usage.input_tokens_known
        || micros_for_tokens(session.usage.input_tokens, price.input_per_million).is_some())
        && (!session.usage.output_tokens_known
            || micros_for_tokens(session.usage.output_tokens, price.output_per_million).is_some())
        && (!session.usage.cached_input_tokens_known
            || micros_for_tokens(session.usage.cached_input_tokens, cached_rate).is_some());
    let Some(cost_microusd) = input_micros
        .checked_add(output_micros)
        .and_then(|value| value.checked_add(cached_micros))
    else {
        return invalid_cost("priced cost exceeds the supported micro-USD range");
    };
    if !arithmetic_valid {
        return invalid_cost(
            "price must be finite and non-negative, and the result must fit micro-USD",
        );
    }
    let input = input_micros as f64 / 1_000_000.0;
    let output = output_micros as f64 / 1_000_000.0;
    let cached = cached_micros as f64 / 1_000_000.0;
    CostBreakdown {
        input_usd: input,
        output_usd: output,
        cached_input_usd: cached,
        total_usd: input + output + cached,
        priced: true,
        usage_complete,
        cost_microusd,
        pricing_source: Some(
            price
                .source
                .clone()
                .unwrap_or_else(|| "local-config".into()),
        ),
        pricing_error: None,
    }
}

fn micros_for_tokens(tokens: u64, price_per_million: f64) -> Option<i64> {
    if !price_per_million.is_finite() || price_per_million < 0.0 {
        return None;
    }
    let micros = (tokens as f64) * price_per_million;
    if !micros.is_finite() || micros > i64::MAX as f64 {
        return None;
    }
    Some(micros.round() as i64)
}

fn invalid_cost(message: &str) -> CostBreakdown {
    CostBreakdown {
        input_usd: 0.0,
        output_usd: 0.0,
        cached_input_usd: 0.0,
        total_usd: 0.0,
        priced: false,
        usage_complete: false,
        cost_microusd: 0,
        pricing_source: None,
        pricing_error: Some(message.into()),
    }
}

pub fn analyze(sessions: Vec<Session>, config: &Config) -> AnalysisReport {
    let mut reports = Vec::new();
    let mut diagnostics = Vec::new();
    for session in sessions {
        let price = config
            .prices
            .iter()
            .find(|p| p.provider == session.provider && p.model == session.model)
            .or_else(|| config.prices.iter().find(|p| p.model == session.model));
        let mut cost = calculate_cost(&session, price);
        if cost.priced && cost.pricing_source.as_deref() == Some("local-config") {
            if let Some(version) = &config.pricing_catalog_version {
                cost.pricing_source = Some(format!("catalog:{version}"));
            }
        }
        let utilization = session
            .context_window
            .filter(|w| {
                *w > 0 && session.usage.input_tokens_known && session.usage.output_tokens_known
            })
            .map(|w| {
                ((session.usage.input_tokens + session.usage.output_tokens) as f64 / w as f64)
                    * 100.0
            });
        let mut local = Vec::new();
        if let Some(error) = &cost.pricing_error {
            local.push(Diagnostic {
                severity: "error".into(),
                code: "invalid-pricing".into(),
                message: format!("Cannot calculate a safe cost: {error}"),
                evidence: format!("provider={}, model={}", session.provider, session.model),
                remediation:
                    "Correct the local price profile or usage values before relying on cost data."
                        .into(),
                confirmed: true,
            });
        } else if !cost.priced {
            local.push(Diagnostic {
                severity: "warning".into(),
                code: "unknown-pricing".into(),
                message: format!("No local price profile for {}", session.model),
                evidence: format!("provider={}, model={}", session.provider, session.model),
                remediation: "Add a model price to config.toml; cost remains unknown until then."
                    .into(),
                confirmed: true,
            });
        }
        if session.usage.measurement != Measurement::Exact {
            local.push(Diagnostic {
                severity: "info".into(),
                code: "estimated-usage".into(),
                message: "Token usage is not provider-reported exact usage".into(),
                evidence: format!("measurement={:?}", session.usage.measurement),
                remediation:
                    "Prefer an adapter that provides usage fields or OpenTelemetry GenAI metrics."
                        .into(),
                confirmed: true,
            });
        }
        if !cost.usage_complete {
            local.push(Diagnostic {
                severity: "warning".into(),
                code: "incomplete-usage".into(),
                message: "One or more token categories were absent from the source".into(),
                evidence: format!("input_known={}, output_known={}, cached_input_known={}", session.usage.input_tokens_known, session.usage.output_tokens_known, session.usage.cached_input_tokens_known),
                remediation: "Treat cost and utilization as partial until the source exports all token categories.".into(),
                confirmed: true,
            });
        }
        if let Some(p) = utilization {
            if p >= 90.0 {
                local.push(Diagnostic {
                    severity: "error".into(),
                    code: "context-near-capacity".into(),
                    message: "Session context is near its configured window".into(),
                    evidence: format!("utilization={p:.1}%"),
                    remediation:
                        "Start a fresh session or review the agent's compaction/context policy."
                            .into(),
                    confirmed: false,
                });
            }
        }
        if session.requests == 0 {
            local.push(Diagnostic {
                severity: "warning".into(),
                code: "missing-request-count".into(),
                message: "Session has no request count".into(),
                evidence: "requests=0".into(),
                remediation:
                    "Use an adapter with request metadata; do not infer request count from tokens."
                        .into(),
                confirmed: false,
            });
        }
        reports.push(SessionReport {
            session,
            cost,
            utilization_percent: utilization,
            diagnostics: local,
        });
    }
    let total_cost_usd = reports.iter().map(|r| r.cost.total_usd).sum();
    let total_input_tokens = reports.iter().map(|r| r.session.usage.input_tokens).sum();
    let total_output_tokens = reports.iter().map(|r| r.session.usage.output_tokens).sum();
    if let Some(limit) = config.budget.session_usd {
        if total_cost_usd > limit {
            diagnostics.push(Diagnostic {
                severity: "error".into(),
                code: "session-budget-exceeded".into(),
                message: format!("Report cost exceeds session budget ${limit:.4}"),
                evidence: format!("cost=${total_cost_usd:.4}"),
                remediation:
                    "Review the report and lower the configured budget or investigate the session."
                        .into(),
                confirmed: true,
            });
        }
    }
    let mut provider_totals = std::collections::BTreeMap::new();
    let mut model_totals = std::collections::BTreeMap::new();
    let mut project_totals = std::collections::BTreeMap::new();
    for item in &reports {
        *provider_totals
            .entry(item.session.provider.clone())
            .or_insert(0.0) += item.cost.total_usd;
        *model_totals
            .entry(item.session.model.clone())
            .or_insert(0.0) += item.cost.total_usd;
        if let Some(project) = &item.session.project {
            *project_totals.entry(project.clone()).or_insert(0.0) += item.cost.total_usd;
        }
    }
    append_group_budget_diagnostics(
        &mut diagnostics,
        "provider",
        &provider_totals,
        &config.budget.provider_usd,
    );
    append_group_budget_diagnostics(
        &mut diagnostics,
        "model",
        &model_totals,
        &config.budget.model_usd,
    );
    append_group_budget_diagnostics(
        &mut diagnostics,
        "project",
        &project_totals,
        &config.budget.project_usd,
    );
    append_period_budget_diagnostics(
        &mut diagnostics,
        &reports,
        config.budget.daily_usd,
        "daily",
        &config.timezone,
    );
    append_period_budget_diagnostics(
        &mut diagnostics,
        &reports,
        config.budget.weekly_usd,
        "weekly",
        &config.timezone,
    );
    append_period_budget_diagnostics(
        &mut diagnostics,
        &reports,
        config.budget.monthly_usd,
        "monthly",
        &config.timezone,
    );
    let mut baseline_costs: Vec<f64> = reports
        .iter()
        .filter(|item| item.cost.priced && item.cost.usage_complete && item.cost.total_usd > 0.0)
        .map(|item| item.cost.total_usd)
        .collect();
    if baseline_costs.len() >= 3 {
        baseline_costs.sort_by(f64::total_cmp);
        let median = baseline_costs[baseline_costs.len() / 2];
        for item in &mut reports {
            if item.cost.priced && item.cost.usage_complete && item.cost.total_usd > median * 3.0 {
                item.diagnostics.push(Diagnostic { severity: "warning".into(), code: "cost-anomaly".into(), message: "Session cost is unusually high compared with this report's median".into(), evidence: format!("cost=${:.6}, median=${median:.6}, ratio={:.2}x", item.cost.total_usd, item.cost.total_usd / median), remediation: "Inspect the session's model, token volume, and repeated requests before changing policy.".into(), confirmed: false });
            }
        }
    }
    AnalysisReport {
        schema_version: 1,
        sessions: reports,
        total_cost_usd,
        total_input_tokens,
        total_output_tokens,
        diagnostics,
    }
}

fn append_group_budget_diagnostics(
    diagnostics: &mut Vec<Diagnostic>,
    dimension: &str,
    totals: &std::collections::BTreeMap<String, f64>,
    limits: &std::collections::BTreeMap<String, f64>,
) {
    for (key, limit) in limits {
        if let Some(total) = totals.get(key) {
            if total > limit {
                diagnostics.push(Diagnostic {
                    severity: "error".into(),
                    code: format!("{dimension}-budget-exceeded"),
                    message: format!(
                        "{dimension} `{key}` exceeds its configured budget ${limit:.4}"
                    ),
                    evidence: format!("cost=${total:.4}"),
                    remediation: format!(
                        "Review {dimension} usage or raise the committed policy deliberately."
                    ),
                    confirmed: true,
                });
            }
        }
    }
}

fn append_period_budget_diagnostics(
    diagnostics: &mut Vec<Diagnostic>,
    reports: &[SessionReport],
    limit: Option<f64>,
    period: &str,
    timezone: &str,
) {
    let Some(limit) = limit else { return };
    let Ok(tz) = timezone.parse::<Tz>() else {
        diagnostics.push(Diagnostic {
            severity: "error".into(),
            code: "invalid-timezone".into(),
            message: format!("Cannot evaluate {period} budget with invalid timezone `{timezone}`"),
            evidence: timezone.into(),
            remediation: "Set budget timezone to a valid IANA timezone.".into(),
            confirmed: true,
        });
        return;
    };
    let mut totals = std::collections::BTreeMap::new();
    for item in reports {
        if !item.cost.priced || !item.cost.usage_complete {
            continue;
        }
        if let Some(key) = period_key(&item.session.started_at, &tz, period) {
            *totals.entry(key).or_insert(0.0) += item.cost.total_usd;
        }
    }
    for (key, total) in totals {
        if total > limit {
            diagnostics.push(Diagnostic { severity: "error".into(), code: format!("{period}-budget-exceeded"), message: format!("{period} budget exceeded for {key}"), evidence: format!("cost=${total:.6}, limit=${limit:.6}, timezone={timezone}"), remediation: "Review the affected time window and adjust the policy deliberately if appropriate.".into(), confirmed: true });
        }
    }
}

fn period_key(started_at: &str, timezone: &Tz, period: &str) -> Option<String> {
    let parsed = DateTime::parse_from_rfc3339(started_at)
        .ok()?
        .with_timezone(timezone);
    match period {
        "daily" => Some(format!(
            "{:04}-{:02}-{:02}",
            parsed.year(),
            parsed.month(),
            parsed.day()
        )),
        "weekly" => {
            let week = parsed.iso_week();
            Some(format!("{:04}-W{:02}", week.year(), week.week()))
        }
        "monthly" => Some(format!("{:04}-{:02}", parsed.year(), parsed.month())),
        _ => None,
    }
}

pub fn markdown(report: &AnalysisReport) -> String {
    let mut out = format!("# ContextGuard report\n\n- Sessions: {}\n- Input tokens: {}\n- Output tokens: {}\n- Estimated cost: ${:.4}\n\n", report.sessions.len(), report.total_input_tokens, report.total_output_tokens, report.total_cost_usd);
    out.push_str("| Agent | Model | Usage | Context | Cost |\n|---|---|---:|---:|---:|\n");
    for r in &report.sessions {
        let usage = r.session.usage.input_tokens + r.session.usage.output_tokens;
        let context = r
            .utilization_percent
            .map(|p| format!("{p:.1}%"))
            .unwrap_or_else(|| "unknown".into());
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            r.session.agent,
            r.session.model,
            usage,
            context,
            if r.cost.priced && r.cost.usage_complete {
                format!("${:.4}", r.cost.total_usd)
            } else if r.cost.priced {
                format!("partial ${:.4}", r.cost.total_usd)
            } else {
                "unknown".into()
            }
        ));
    }
    if !report.diagnostics.is_empty() {
        out.push_str("\n## Report diagnostics\n\n");
        for d in &report.diagnostics {
            out.push_str(&format!(
                "- **{}** `{}`: {}\n",
                d.severity, d.code, d.message
            ));
        }
    }
    out
}

pub fn demo_sessions() -> Vec<Session> {
    vec![
        Session {
            id: "demo-short".into(),
            agent: "ContextGuard demo".into(),
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            started_at: "2026-01-15T09:00:00Z".into(),
            ended_at: Some("2026-01-15T09:18:00Z".into()),
            context_window: Some(128_000),
            usage: Usage {
                input_tokens: 18_400,
                output_tokens: 4_200,
                cached_input_tokens: 2_000,
                reasoning_tokens: 0,
                input_tokens_known: true,
                output_tokens_known: true,
                cached_input_tokens_known: true,
                measurement: Measurement::Exact,
            },
            requests: 6,
            project: Some("sample-api".into()),
            source: "synthetic demo data".into(),
        },
        Session {
            id: "demo-long".into(),
            agent: "ContextGuard demo".into(),
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            started_at: "2026-01-15T10:00:00Z".into(),
            ended_at: None,
            context_window: Some(64_000),
            usage: Usage {
                input_tokens: 28_900,
                output_tokens: 6_800,
                cached_input_tokens: 0,
                reasoning_tokens: 1_200,
                input_tokens_known: true,
                output_tokens_known: true,
                cached_input_tokens_known: true,
                measurement: Measurement::Estimated,
            },
            requests: 14,
            project: Some("sample-api".into()),
            source: "synthetic demo data".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cost_uses_per_million_rates() {
        let s = &demo_sessions()[0];
        let p = Price {
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            input_per_million: 10.0,
            output_per_million: 30.0,
            cached_input_per_million: Some(1.0),
            source: Some("unit-test-catalog".into()),
        };
        let c = calculate_cost(s, Some(&p));
        assert!((c.total_usd - 0.312).abs() < 0.0001);
    }
    #[test]
    fn cost_rejects_non_finite_or_overflowing_prices() {
        let mut session = demo_sessions()[0].clone();
        session.usage.input_tokens = u64::MAX;
        let price = Price {
            provider: session.provider.clone(),
            model: session.model.clone(),
            input_per_million: f64::MAX,
            output_per_million: 1.0,
            cached_input_per_million: None,
            source: None,
        };
        let cost = calculate_cost(&session, Some(&price));
        assert!(!cost.priced);
        assert!(cost.pricing_error.is_some());
    }
    #[test]
    fn analysis_surfaces_unknown_pricing() {
        let r = analyze(demo_sessions(), &Config::default());
        assert!(r.sessions[0]
            .diagnostics
            .iter()
            .any(|d| d.code == "unknown-pricing"));
    }
    #[test]
    fn markdown_is_machine_stable_enough_for_export() {
        let r = analyze(demo_sessions(), &Config::default());
        assert!(markdown(&r).contains("ContextGuard report"));
    }
    #[test]
    fn scoped_budget_limit_produces_a_diagnostic() {
        let mut config = Config::default();
        config.prices.push(Price {
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            input_per_million: 10.0,
            output_per_million: 30.0,
            cached_input_per_million: Some(1.0),
            source: Some("unit-test-catalog".into()),
        });
        config
            .budget
            .provider_usd
            .insert("openai-compatible".into(), 0.0001);
        let report = analyze(demo_sessions(), &config);
        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "provider-budget-exceeded"));
    }
    #[test]
    fn high_cost_session_gets_transparent_anomaly_evidence() {
        let mut sessions = demo_sessions();
        let mut high = sessions[0].clone();
        high.id = "demo-high".into();
        high.usage.input_tokens = 500_000;
        sessions.push(high);
        let mut config = Config::default();
        config.prices.push(Price {
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            input_per_million: 10.0,
            output_per_million: 30.0,
            cached_input_per_million: Some(1.0),
            source: Some("unit-test-catalog".into()),
        });
        let report = analyze(sessions, &config);
        assert!(report.sessions.iter().any(|item| item
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "cost-anomaly" && !diagnostic.confirmed)));
    }
    #[test]
    fn daily_budget_uses_configured_timezone_calendar() {
        let mut config = Config {
            timezone: "Europe/Madrid".into(),
            ..Config::default()
        };
        config.budget.daily_usd = Some(0.1);
        config.prices.push(Price {
            provider: "openai-compatible".into(),
            model: "demo-coder".into(),
            input_per_million: 10.0,
            output_per_million: 30.0,
            cached_input_per_million: Some(1.0),
            source: Some("unit-test-catalog".into()),
        });
        let report = analyze(demo_sessions(), &config);
        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "daily-budget-exceeded"
                && diagnostic.evidence.contains("timezone=Europe/Madrid")));
    }
}
