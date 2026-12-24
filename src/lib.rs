use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum Measurement {
    Exact,
    Estimated,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cached_input_tokens: u64,
    #[serde(default)]
    pub reasoning_tokens: u64,
    pub measurement: Measurement,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    #[serde(default)]
    pub daily_usd: Option<f64>,
    #[serde(default)]
    pub monthly_usd: Option<f64>,
    #[serde(default)]
    pub session_usd: Option<f64>,
    #[serde(default = "default_warning")]
    pub warning_percent: u8,
}

fn default_warning() -> u8 {
    80
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            daily_usd: None,
            monthly_usd: None,
            session_usd: None,
            warning_percent: default_warning(),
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
}

fn default_schema() -> u32 {
    1
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: default_schema(),
            prices: Vec::new(),
            budget: Budget::default(),
            session_paths: Vec::new(),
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
    Ok(config)
}

pub fn default_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("contextguard").join("config.toml"))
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
        let text = fs::read_to_string(&file)
            .with_context(|| format!("reading session {}", file.display()))?;
        let mut session: Session = serde_json::from_str(&text)
            .with_context(|| format!("parsing session {}", file.display()))?;
        if session.source.is_empty() {
            session.source = file.display().to_string();
        }
        sessions.push(session);
    }
    Ok(sessions)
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
    let Some(price) = price else {
        return CostBreakdown {
            input_usd: 0.0,
            output_usd: 0.0,
            cached_input_usd: 0.0,
            total_usd: 0.0,
            priced: false,
        };
    };
    let input = session.usage.input_tokens as f64 / 1_000_000.0 * price.input_per_million;
    let output = session.usage.output_tokens as f64 / 1_000_000.0 * price.output_per_million;
    let cached = session.usage.cached_input_tokens as f64 / 1_000_000.0
        * price
            .cached_input_per_million
            .unwrap_or(price.input_per_million);
    CostBreakdown {
        input_usd: input,
        output_usd: output,
        cached_input_usd: cached,
        total_usd: input + output + cached,
        priced: true,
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
        let cost = calculate_cost(&session, price);
        let utilization = session.context_window.filter(|w| *w > 0).map(|w| {
            ((session.usage.input_tokens + session.usage.output_tokens) as f64 / w as f64) * 100.0
        });
        let mut local = Vec::new();
        if !cost.priced {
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
    AnalysisReport {
        schema_version: 1,
        sessions: reports,
        total_cost_usd,
        total_input_tokens,
        total_output_tokens,
        diagnostics,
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
            if r.cost.priced {
                format!("${:.4}", r.cost.total_usd)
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
        };
        let c = calculate_cost(s, Some(&p));
        assert!((c.total_usd - 0.312).abs() < 0.0001);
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
}
