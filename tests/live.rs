//! End-to-end test against a running stack. Skipped unless asked for:
//!
//! ```text
//! QUMAIL_LIVE_API=http://localhost:8080 cargo test --test live -- --ignored
//! ```
//!
//! `docker compose run --rm test` runs it against the `api` service.

use std::time::Duration;

use serde_json::Value;

fn api() -> String {
    std::env::var("QUMAIL_LIVE_API").unwrap_or_else(|_| "http://localhost:8080".into())
}

#[tokio::test]
#[ignore = "needs a running stack; set QUMAIL_LIVE_API"]
async fn live_stack_runs_every_scenario() {
    let api = api();
    let client = reqwest::Client::new();

    // Wait for the stack to come up.
    let mut ready = false;
    for _ in 0..120 {
        if let Ok(res) = client.get(format!("{}/ready", api)).send().await {
            if res.status().is_success() {
                ready = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert!(ready, "{}/ready never answered 200", api);

    let res = client.get(format!("{}/health", api)).header("X-Correlation-Id", "live-test").send().await.unwrap();
    assert_eq!(res.headers()["x-correlation-id"], "live-test");

    let out = tempfile::tempdir().unwrap();
    let opts = qumail::batch::BatchOptions::new(api.clone(), out.path());
    let scenarios = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios");
    let summary = qumail::batch::run(std::path::Path::new(scenarios), &opts).await.unwrap();
    let report: Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary.failed, 0, "{:#}", report);
    assert!(summary.passed >= 5);
}
