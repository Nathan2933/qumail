//! Batch runner behind `qumail-cli batch run <folder|file> --api URL --out DIR`.
//!
//! A scenario file is JSON:
//!
//! ```json
//! {
//!   "name": "alice sends bob a message",
//!   "steps": [
//!     { "name": "register alice", "method": "POST", "path": "/api/v1/auth/register",
//!       "body": { "username": "alice-${run_id}", "email": "alice-${run_id}@example.test", "password": "pw" },
//!       "expect_status": 201, "save": { "alice_id": "/user/id" } },
//!     { "name": "benchmark", "method": "POST", "path": "/api/v1/jobs/benchmark",
//!       "body": { "iterations": 3 }, "expect_status": 202,
//!       "wait_for_job": true, "expect_job_status": "succeeded", "download_files": true }
//!   ]
//! }
//! ```
//!
//! `${run_id}`, `${scenario}` and any value saved by an earlier step (`save`
//! maps a variable name to a JSON pointer into the response) are replaced in
//! paths, bodies and form fields. Every POST carries an Idempotency-Key made
//! from the run id, file and step, so retries of retryable errors are safe.
//!
//! Results go to one folder: `<out>/<scenario>/result.json`, downloaded job
//! files under `<out>/<scenario>/files/`, and `<out>/summary.json`.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct BatchOptions {
    pub api: String,
    pub out: PathBuf,
    pub run_id: Option<String>,
    pub job_timeout: Duration,
    pub poll_interval: Duration,
    pub max_attempts: u32,
}

impl BatchOptions {
    pub fn new(api: impl Into<String>, out: impl Into<PathBuf>) -> Self {
        Self {
            api: api.into().trim_end_matches('/').to_string(),
            out: out.into(),
            run_id: None,
            job_timeout: Duration::from_secs(300),
            poll_interval: Duration::from_millis(250),
            max_attempts: 3,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Scenario {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
pub struct MultipartFile {
    pub name: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct MultipartSpec {
    /// Sorted, so a re-sent form has the same bytes and replays cleanly.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    pub file: Option<MultipartFile>,
}

#[derive(Debug, Deserialize)]
pub struct Step {
    pub name: String,
    #[serde(default = "default_method")]
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: Option<Value>,
    #[serde(default)]
    pub multipart: Option<MultipartSpec>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    /// Overrides the generated Idempotency-Key (to show a replay, say).
    pub idempotency_key: Option<String>,
    #[serde(default)]
    pub expect_replayed: Option<bool>,
    pub expect_status: Option<u16>,
    pub expect_error_code: Option<String>,
    #[serde(default)]
    pub save: HashMap<String, String>,
    #[serde(default)]
    pub wait_for_job: bool,
    pub expect_job_status: Option<String>,
    #[serde(default)]
    pub download_files: bool,
}

fn default_method() -> String {
    "GET".into()
}

#[derive(Debug, Serialize)]
pub struct StepResult {
    pub name: String,
    pub ok: bool,
    pub status: Option<u16>,
    pub attempts: u32,
    pub duration_ms: f64,
    pub replayed: bool,
    pub response: Value,
    pub job: Option<Value>,
    pub files: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ScenarioResult {
    pub file: String,
    pub name: String,
    pub ok: bool,
    pub steps: Vec<StepResult>,
}

#[derive(Debug, Serialize)]
pub struct BatchSummary {
    pub run_id: String,
    pub api: String,
    pub started_at: String,
    pub finished_at: String,
    pub passed: usize,
    pub failed: usize,
    pub scenarios: Vec<Value>,
}

/// All `*.json` scenario files under `path` (or `path` itself), sorted.
pub fn collect_scenarios(path: &Path) -> anyhow::Result<Vec<PathBuf>> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        bail!("{} is not a file or folder", path.display());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(path)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().map(|e| e == "json").unwrap_or(false))
        .collect();
    files.sort();
    if files.is_empty() {
        bail!("no .json scenario files in {}", path.display());
    }
    Ok(files)
}

fn substitute(value: &Value, vars: &HashMap<String, String>) -> Value {
    match value {
        Value::String(s) => Value::String(substitute_str(s, vars)),
        Value::Array(items) => Value::Array(items.iter().map(|v| substitute(v, vars)).collect()),
        Value::Object(map) => Value::Object(map.iter().map(|(k, v)| (k.clone(), substitute(v, vars))).collect()),
        other => other.clone(),
    }
}

fn substitute_str(s: &str, vars: &HashMap<String, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("${{{}}}", k), v);
    }
    out
}

fn is_retryable(status: u16, body: &Value) -> bool {
    body.pointer("/error/retryable").and_then(|v| v.as_bool()).unwrap_or(status >= 500 || status == 429)
}

pub async fn run(path: &Path, opts: &BatchOptions) -> anyhow::Result<BatchSummary> {
    let files = collect_scenarios(path)?;
    let run_id = opts
        .run_id
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string()[..12].to_string());
    let started_at = chrono::Utc::now().to_rfc3339();
    tokio::fs::create_dir_all(&opts.out).await.with_context(|| format!("creating {}", opts.out.display()))?;
    let client = reqwest::Client::builder().timeout(Duration::from_secs(60)).build()?;

    let mut scenarios = Vec::new();
    let (mut passed, mut failed) = (0, 0);
    for file in &files {
        let result = run_scenario(&client, file, &run_id, opts).await;
        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("scenario").to_string();
        let result = match result {
            Ok(r) => r,
            Err(e) => ScenarioResult {
                file: file.display().to_string(),
                name: stem.clone(),
                ok: false,
                steps: vec![StepResult {
                    name: "load scenario".into(),
                    ok: false,
                    status: None,
                    attempts: 0,
                    duration_ms: 0.0,
                    replayed: false,
                    response: Value::Null,
                    job: None,
                    files: vec![],
                    error: Some(format!("{:#}", e)),
                }],
            },
        };
        let dir = opts.out.join(&stem);
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join("result.json"), serde_json::to_vec_pretty(&result)?).await?;
        if result.ok { passed += 1 } else { failed += 1 }
        scenarios.push(json!({
            "file": result.file,
            "name": result.name,
            "ok": result.ok,
            "steps_passed": result.steps.iter().filter(|s| s.ok).count(),
            "steps_failed": result.steps.iter().filter(|s| !s.ok).count(),
            "result": format!("{}/result.json", stem),
        }));
    }

    let summary = BatchSummary {
        run_id,
        api: opts.api.clone(),
        started_at,
        finished_at: chrono::Utc::now().to_rfc3339(),
        passed,
        failed,
        scenarios,
    };
    tokio::fs::write(opts.out.join("summary.json"), serde_json::to_vec_pretty(&summary)?).await?;
    Ok(summary)
}

async fn run_scenario(
    client: &reqwest::Client,
    file: &Path,
    run_id: &str,
    opts: &BatchOptions,
) -> anyhow::Result<ScenarioResult> {
    let raw = tokio::fs::read_to_string(file).await.with_context(|| format!("reading {}", file.display()))?;
    let scenario: Scenario = serde_json::from_str(&raw).with_context(|| format!("parsing {}", file.display()))?;
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("scenario").to_string();
    let files_dir = opts.out.join(&stem).join("files");

    let mut vars = HashMap::new();
    vars.insert("run_id".to_string(), run_id.to_string());
    vars.insert("scenario".to_string(), stem.clone());

    let mut steps = Vec::new();
    let mut ok = true;
    for (index, step) in scenario.steps.iter().enumerate() {
        // Once a step fails, later steps would only fail for the same reason.
        if !ok {
            steps.push(StepResult {
                name: step.name.clone(),
                ok: false,
                status: None,
                attempts: 0,
                duration_ms: 0.0,
                replayed: false,
                response: Value::Null,
                job: None,
                files: vec![],
                error: Some("skipped after an earlier failure".into()),
            });
            continue;
        }
        let key = match &step.idempotency_key {
            Some(k) => substitute_str(k, &vars),
            None => format!("batch-{}-{}-{}", run_id, stem, index),
        };
        let result = run_step(client, step, &key, &mut vars, &files_dir, index, opts).await;
        ok = result.ok;
        steps.push(result);
    }
    Ok(ScenarioResult { file: file.display().to_string(), name: scenario.name, ok, steps })
}

async fn send(
    client: &reqwest::Client,
    step: &Step,
    url: &str,
    key: &str,
    vars: &HashMap<String, String>,
) -> anyhow::Result<reqwest::Response> {
    let method = reqwest::Method::from_bytes(step.method.to_uppercase().as_bytes())?;
    let mut req = client.request(method.clone(), url);
    if method == reqwest::Method::POST {
        req = req.header("Idempotency-Key", key);
    }
    for (k, v) in &step.headers {
        req = req.header(k, substitute_str(v, vars));
    }
    if let Some(mp) = &step.multipart {
        let mut form = reqwest::multipart::Form::new();
        for (k, v) in &mp.fields {
            form = form.text(k.clone(), substitute_str(v, vars));
        }
        if let Some(f) = &mp.file {
            form = form.part(
                "file",
                reqwest::multipart::Part::bytes(substitute_str(&f.content, vars).into_bytes()).file_name(f.name.clone()),
            );
        }
        req = req.multipart(form);
    } else if let Some(body) = &step.body {
        req = req.json(&substitute(body, vars));
    }
    Ok(req.send().await?)
}

#[allow(clippy::too_many_arguments)]
async fn run_step(
    client: &reqwest::Client,
    step: &Step,
    key: &str,
    vars: &mut HashMap<String, String>,
    files_dir: &Path,
    index: usize,
    opts: &BatchOptions,
) -> StepResult {
    let started = Instant::now();
    let url = format!("{}{}", opts.api, substitute_str(&step.path, vars));
    let mut result = StepResult {
        name: step.name.clone(),
        ok: false,
        status: None,
        attempts: 0,
        duration_ms: 0.0,
        replayed: false,
        response: Value::Null,
        job: None,
        files: vec![],
        error: None,
    };

    let outcome: anyhow::Result<()> = async {
        let mut last_err = None;
        for attempt in 1..=opts.max_attempts.max(1) {
            result.attempts = attempt;
            match send(client, step, &url, key, vars).await {
                Ok(res) => {
                    let status = res.status().as_u16();
                    result.replayed = res
                        .headers()
                        .get("idempotent-replayed")
                        .map(|v| v == "true")
                        .unwrap_or(false);
                    let text = res.text().await.unwrap_or_default();
                    let body: Value = serde_json::from_str(&text).unwrap_or(Value::String(text));
                    result.status = Some(status);
                    result.response = body.clone();
                    let expected = step.expect_status.map(|e| e == status).unwrap_or(status < 400);
                    if !expected && is_retryable(status, &body) && attempt < opts.max_attempts {
                        tokio::time::sleep(Duration::from_millis(300 * attempt as u64)).await;
                        continue;
                    }
                    last_err = None;
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    if attempt < opts.max_attempts {
                        tokio::time::sleep(Duration::from_millis(300 * attempt as u64)).await;
                    }
                }
            }
        }
        if let Some(e) = last_err {
            return Err(e.context(format!("{} {}", step.method, url)));
        }

        let status = result.status.unwrap_or(0);
        match step.expect_status {
            Some(expected) if expected != status => bail!("expected HTTP {}, got {}", expected, status),
            None if status >= 400 => bail!("request failed with HTTP {}", status),
            _ => {}
        }
        if let Some(expected) = step.expect_replayed {
            if expected != result.replayed {
                bail!("expected Idempotent-Replayed: {}, got {}", expected, result.replayed);
            }
        }
        if let Some(code) = &step.expect_error_code {
            let got = result.response.pointer("/error/code").and_then(|v| v.as_str()).unwrap_or("");
            if got != code {
                bail!("expected error code {}, got {:?}", code, got);
            }
        }
        for (name, pointer) in &step.save {
            let value = result
                .response
                .pointer(pointer)
                .ok_or_else(|| anyhow!("response has nothing at {} to save as {}", pointer, name))?;
            let text = value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string());
            vars.insert(name.clone(), text);
        }

        if step.wait_for_job {
            let job_id = result
                .response
                .get("job_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("wait_for_job is set but the response has no job_id"))?
                .to_string();
            let job = wait_for_job(client, &opts.api, &job_id, opts).await?;
            let status = job.get("status").and_then(|v| v.as_str()).unwrap_or("").to_string();
            result.job = Some(job.clone());
            vars.insert("job_id".into(), job_id);
            let expected = step.expect_job_status.clone().unwrap_or_else(|| "succeeded".into());
            if status != expected {
                bail!("job ended as {}, expected {} ({})", status, expected, job.get("error").cloned().unwrap_or(Value::Null));
            }
            if step.download_files {
                if let Some(links) = job.pointer("/links/files").and_then(|v| v.as_object()) {
                    tokio::fs::create_dir_all(files_dir).await?;
                    for (name, url) in links {
                        let url = url.as_str().unwrap_or_default();
                        let res = client.get(url).send().await?;
                        if !res.status().is_success() {
                            bail!("downloading {} failed with HTTP {}", name, res.status());
                        }
                        let bytes = res.bytes().await?;
                        let local = format!("{:02}-{}", index, crate::storage::safe_file_name(name));
                        tokio::fs::write(files_dir.join(&local), &bytes).await?;
                        result.files.push(format!("files/{}", local));
                    }
                }
            }
        }
        Ok(())
    }
    .await;

    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    match outcome {
        Ok(()) => result.ok = true,
        Err(e) => result.error = Some(format!("{:#}", e)),
    }
    result
}

async fn wait_for_job(client: &reqwest::Client, api: &str, job_id: &str, opts: &BatchOptions) -> anyhow::Result<Value> {
    let deadline = Instant::now() + opts.job_timeout;
    loop {
        let job: Value = client.get(format!("{}/api/v1/jobs/{}", api, job_id)).send().await?.json().await?;
        match job.get("status").and_then(|v| v.as_str()) {
            Some("succeeded") | Some("failed") => return Ok(job),
            _ if Instant::now() > deadline => bail!("job {} did not finish within {:?}", job_id, opts.job_timeout),
            _ => tokio::time::sleep(opts.poll_interval).await,
        }
    }
}
