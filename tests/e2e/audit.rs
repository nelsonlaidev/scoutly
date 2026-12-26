use std::env;
use std::fs;
use std::path::PathBuf;

use crate::common::server::TestServer;
use crate::common::{AUDITED_AT_PLACEHOLDER, ORIGIN_PLACEHOLDER, fixture};
use crate::{assert_command_succeeded, run};

fn render_audit_config(directory: &tempfile::TempDir, origin: &str, name: &str) -> PathBuf {
    let template =
        fs::read_to_string(fixture("config/audit.yaml")).expect("read audit config template");

    let path = directory.path().join(name);

    fs::write(&path, template.replace(ORIGIN_PLACEHOLDER, origin))
        .expect("write rendered audit config");

    path
}

fn normalize_json_report(output: &[u8], origin: &str) -> serde_json::Value {
    let mut report: serde_json::Value =
        serde_json::from_slice(output).expect("JSON report is valid JSON");

    normalize_json_strings(&mut report, origin);

    let audited_at = report
        .get_mut("audited_at")
        .expect("JSON report includes audited_at");

    *audited_at = serde_json::Value::String(AUDITED_AT_PLACEHOLDER.to_owned());

    report
}

fn normalize_json_strings(value: &mut serde_json::Value, origin: &str) {
    match value {
        serde_json::Value::String(value) => {
            *value = value.replace(origin, ORIGIN_PLACEHOLDER);
        }
        serde_json::Value::Array(values) => {
            for value in values {
                normalize_json_strings(value, origin);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                normalize_json_strings(value, origin);
            }
        }
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
    }
}

fn normalize_text_report(output: &[u8], origin: &str) -> String {
    let text = String::from_utf8(output.to_owned()).expect("text report is UTF-8");

    text.replace(origin, ORIGIN_PLACEHOLDER)
        .lines()
        .map(|line| {
            if line.starts_with("Audited: ") {
                format!("Audited: {AUDITED_AT_PLACEHOLDER}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn assert_fixture(relative: &str, actual: &str) {
    if env::var_os("SCOUTLY_DUMP_FIXTURES").is_some() {
        println!("--- {relative} ---\n{actual}--- end {relative} ---");
        return;
    }

    let expected = fs::read_to_string(fixture(relative))
        .unwrap_or_else(|error| panic!("read {relative}: {error}"));

    assert_eq!(actual, expected, "fixture {relative} drifted");
}

fn assert_json_fixture(relative: &str, actual: &serde_json::Value) {
    if env::var_os("SCOUTLY_DUMP_FIXTURES").is_some() {
        println!(
            "--- {relative} ---\n{}\n--- end {relative} ---",
            serde_json::to_string_pretty(actual).expect("serialize normalized JSON")
        );
        return;
    }

    let expected: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(fixture(relative))
            .unwrap_or_else(|error| panic!("read {relative}: {error}")),
    )
    .unwrap_or_else(|error| panic!("parse {relative}: {error}"));

    assert_eq!(*actual, expected, "fixture {relative} drifted");
}

#[test]
fn audit_outputs_match_fixtures() {
    let directory = tempfile::tempdir().expect("create test temp directory");

    let json_server = TestServer::start();
    let json_config = render_audit_config(&directory, json_server.origin(), "audit-json.yaml");
    let json_output = run(&[
        "--config",
        json_config.to_str().expect("audit config path is UTF-8"),
        "--format=json",
        json_server.origin(),
    ]);

    assert_command_succeeded("JSON audit", &json_output);
    assert_json_fixture(
        "output/report.json",
        &normalize_json_report(&json_output.stdout, json_server.origin()),
    );
    assert_fixture(
        "output/progress.txt",
        &String::from_utf8(json_output.stderr.clone())
            .expect("progress output is UTF-8")
            .replace(json_server.origin(), ORIGIN_PLACEHOLDER),
    );
    assert_fixture("http/trace.json", &json_server.trace_json());

    let text_server = TestServer::start();
    let text_config = render_audit_config(&directory, text_server.origin(), "audit-text.yaml");
    let text_output = run(&[
        "--config",
        text_config.to_str().expect("audit config path is UTF-8"),
        "--format=text",
        "--progress=never",
        text_server.origin(),
    ]);

    assert_command_succeeded("text audit", &text_output);
    assert_fixture(
        "output/report.txt",
        &normalize_text_report(&text_output.stdout, text_server.origin()),
    );

    assert!(text_output.stderr.is_empty());
}

#[test]
fn thresholds_use_reported_severity_and_preserve_output() {
    let server = TestServer::start();
    let dir = tempfile::tempdir().unwrap();
    let config = render_audit_config(&dir, server.origin(), "audit.yaml");
    let output = run(&[
        server.origin(),
        "--config",
        config.to_str().unwrap(),
        "--fail-on=error",
    ]);
    assert_eq!(output.status.code(), Some(3));
    assert_json_fixture(
        "output/report.json",
        &normalize_json_report(&output.stdout, server.origin()),
    );
    let html = run(&[
        server.origin(),
        "--config",
        config.to_str().unwrap(),
        "--format=html",
        "--fail-on=warning",
    ]);
    assert_eq!(html.status.code(), Some(3));
    let html = String::from_utf8(html.stdout).unwrap();
    assert_eq!(html.matches("<article>").count(), 4);
    assert!(html.contains(&format!("<span>Found on</span> {}/", server.origin())));
    let clean = run(&[
        &format!("{}/sitemap-only", server.origin()),
        "--no-config",
        "--no-sitemaps",
        "--fail-on=warning",
    ]);
    assert_command_succeeded("clean page", &clean);
    let config = dir.path().join("rules.toml");
    for (rules, level, status) in [
        ("", "error", 3),
        ("broken_link = \"warning\"", "error", 0),
        ("broken_link = \"warning\"", "warning", 3),
        ("broken_link = \"off\"", "warning", 0),
        ("broken_link = \"info\"", "warning", 0),
    ] {
        fs::write(
            &config,
            format!("max_depth = 0\nsitemaps = false\n[rules]\n{rules}\n"),
        )
        .unwrap();
        let output = run(&[
            server.origin(),
            "--config",
            config.to_str().unwrap(),
            "--fail-on",
            level,
        ]);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        assert!(output.stdout.starts_with(b"Scoutly Audit Report"));
    }
    fs::write(
        &config,
        format!(
            r#"max_depth = 0
sitemaps = false
[[ignore_rules]]
url_prefix = "{}/broken"
rules = ["broken_link"]
"#,
            server.origin()
        ),
    )
    .unwrap();
    let ignored = run(&[
        server.origin(),
        "--config",
        config.to_str().unwrap(),
        "--fail-on=warning",
    ]);
    assert_command_succeeded("ignored link", &ignored);
    assert!(
        String::from_utf8(ignored.stdout)
            .unwrap()
            .contains("1 broken")
    );
    for args in [
        vec!["--fail-on=error"],
        vec![server.origin(), "--fail-on=info"],
        vec![server.origin(), "--baseline=x"],
    ] {
        assert_eq!(run(&args).status.code(), Some(2));
    }
}

#[test]
fn baseline_matches_targets_and_counts_without_changing_the_current_report() {
    let server = TestServer::start();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("previous.json");
    let config = render_audit_config(&dir, server.origin(), "audit.yaml");
    let args = [
        server.origin(),
        "--config",
        config.to_str().unwrap(),
        "--fail-on=warning",
        "--baseline",
        path.to_str().unwrap(),
    ];
    let first = run(&args[..3]);
    let mut previous: scoutly::Report = serde_json::from_slice(&first.stdout).unwrap();
    previous.issues.reverse();
    previous.audited_at = time::OffsetDateTime::UNIX_EPOCH;
    previous.issues[0].message.clear();
    let compare = |baseline: &scoutly::Report, expected| {
        let mut baseline = baseline.clone();
        baseline.refresh_summary();
        fs::write(&path, serde_json::to_vec(&baseline).unwrap()).unwrap();
        let output = run(&args);
        assert_eq!(output.status.code(), Some(expected), "{output:?}");
        assert_json_fixture(
            "output/report.json",
            &normalize_json_report(&output.stdout, server.origin()),
        );
    };
    compare(&previous, 0);
    let saved = previous.issues.remove(0);
    compare(&previous, 3);
    previous.issues.push(saved.clone());
    previous.issues.push(saved.clone());
    compare(&previous, 0);
    previous.issues.pop();
    previous.issues.last_mut().unwrap().severity = scoutly::Severity::Warning;
    compare(&previous, 3);
    previous
        .issues
        .last_mut()
        .unwrap()
        .target
        .url
        .push_str("-other");
    compare(&previous, 3);
    let inconsistent = serde_json::to_vec(&previous).unwrap();
    previous.refresh_summary();
    previous.url.push_str("other");
    for bytes in [
        b"{".to_vec(),
        inconsistent,
        serde_json::to_vec(&previous).unwrap(),
    ] {
        fs::write(&path, bytes).unwrap();
        let output = run(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("baseline")
        );
    }
}
