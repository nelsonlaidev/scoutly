use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use scoutly::{OutputFormat, Report, Severity, TargetType};
use thiserror::Error;
use time::UtcOffset;

#[derive(Debug, Error)]
pub(crate) enum OutputError {
    #[error("encode JSON report: {0}")]
    Json(#[from] serde_json::Error),
}

pub(crate) fn format_report(report: &Report, format: OutputFormat) -> Result<String, OutputError> {
    match format {
        OutputFormat::Json => Ok(serde_json::to_string_pretty(report)?),
        OutputFormat::Html => Ok(format_html_report(report)),
        OutputFormat::Text => Ok(format_text_report(report)),
    }
}

fn format_text_report(report: &Report) -> String {
    let summary = &report.summary;

    let mut lines = vec![
        "Scoutly Audit Report".to_owned(),
        format!("URL: {}", report.url),
        format!("Audited: {}", audited_timestamp(report.audited_at)),
        String::new(),
        "Summary".to_owned(),
        format!("Pages: {}", summary.pages),
        format!(
            "Links: {} total, {} checked, {} broken, {} blocked, {} redirected",
            summary.links.total,
            summary.links.checked,
            summary.links.broken,
            summary.links.blocked,
            summary.links.redirected,
        ),
        format!(
            "Images: {} total, {} checked, {} broken, {} blocked, {} invalid, {} redirected",
            summary.images.total,
            summary.images.checked,
            summary.images.broken,
            summary.images.blocked,
            summary.images.invalid,
            summary.images.redirected,
        ),
        format!(
            "Issues: {} total, {}, {}, {} info",
            summary.issues.total,
            format_count(summary.issues.error, "error", "errors"),
            format_count(summary.issues.warning, "warning", "warnings"),
            summary.issues.info,
        ),
    ];

    if report.issues.is_empty() {
        lines.extend([String::new(), "No issues found.".to_owned()]);
        return lines.join("\n");
    }

    let sources = referring_pages(report);

    let mut grouped = [Vec::new(), Vec::new(), Vec::new()];

    for issue in &report.issues {
        grouped[match issue.severity {
            Severity::Error => 0,
            Severity::Warning => 1,
            Severity::Info => 2,
        }]
        .push(issue);
    }

    for (issues, heading) in grouped.into_iter().zip(["Errors", "Warnings", "Info"]) {
        if issues.is_empty() {
            continue;
        }

        lines.extend([String::new(), format!("{heading} ({})", issues.len())]);

        for issue in issues {
            let target_label = match issue.target.target_type {
                TargetType::Page => "Page",
                TargetType::Link => "Link",
                TargetType::Image => "Image",
            };
            lines.extend([
                format!("- {} [{}]", issue.message, issue.code.as_str()),
                format!("  {target_label}: {}", issue.target.url),
            ]);
            if let Some(pages) = sources.get(&(issue.target.target_type, issue.target.url.as_str()))
            {
                lines.extend(pages.iter().map(|page| format!("  Found on: {page}")));
            }
        }
    }

    lines.join("\n")
}

fn format_count(count: usize, singular: &str, plural: &str) -> String {
    let label = if count == 1 { singular } else { plural };
    format!("{count} {label}")
}

fn referring_pages(report: &Report) -> HashMap<(TargetType, &str), Vec<&str>> {
    let mut sources: HashMap<_, Vec<_>> = report
        .issues
        .iter()
        .filter(|issue| issue.target.target_type != TargetType::Page)
        .map(|issue| {
            (
                (issue.target.target_type, issue.target.url.as_str()),
                Vec::new(),
            )
        })
        .collect();
    if sources.is_empty() {
        return sources;
    }
    for link in &report.links {
        if let Some(pages) = sources.get_mut(&(TargetType::Link, link.url.as_str())) {
            pages.extend(link.found_on.iter().map(|item| item.page_url.as_str()));
        }
    }
    for image in &report.images {
        if let Some(pages) = sources.get_mut(&(TargetType::Image, image.url.as_str())) {
            pages.extend(image.found_on.iter().map(|item| item.page_url.as_str()));
        }
    }
    for pages in sources.values_mut() {
        let mut seen = HashSet::new();
        pages.retain(|page| seen.insert(*page));
    }
    sources
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn format_html_report(report: &Report) -> String {
    let summary = &report.summary;
    let counts = &summary.issues;
    let mut html = format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Scoutly audit · {url}</title>
<style>{css}</style></head><body><main>
<header><strong>Scoutly</strong> <time>{date}</time></header>
<h1>{url}</h1>
<p>{pages} pages · {links} links · {images} images</p>
<section aria-label="Issue counts">
<div><b>{total}</b> Total issues</div>
<div class="error"><b>{errors}</b> Errors</div>
<div class="warning"><b>{warnings}</b> Warnings</div>
<div class="info"><b>{info}</b> Info</div>
</section>"#,
        css = include_str!("report.css"),
        url = escape_html(&report.url),
        date = audited_timestamp(report.audited_at),
        pages = summary.pages,
        links = summary.links.total,
        images = summary.images.total,
        total = counts.total,
        errors = counts.error,
        warnings = counts.warning,
        info = counts.info
    );
    if report.issues.is_empty() {
        html.push_str("<p>No issues found.</p>");
    } else {
        let sources = referring_pages(report);
        for severity in [Severity::Error, Severity::Warning, Severity::Info] {
            for issue in report
                .issues
                .iter()
                .filter(|issue| issue.severity == severity)
            {
                let target = &issue.target;
                write!(
                    html,
                    r#"<article><strong class="{level}">{level}</strong> <code>{code}</code>
<h2>{message}</h2><p><span>{kind}</span> {url}</p>"#,
                    level = severity.as_str(),
                    code = issue.code.as_str(),
                    message = escape_html(&issue.message),
                    kind = target.target_type.as_str(),
                    url = escape_html(&target.url)
                )
                .unwrap();
                if let Some(pages) = sources.get(&(target.target_type, target.url.as_str())) {
                    for page in pages {
                        write!(html, "<p><span>Found on</span> {}</p>", escape_html(page)).unwrap();
                    }
                }
                html.push_str("</article>");
            }
        }
    }
    html.push_str("</main></body></html>");
    html
}

fn audited_timestamp(value: time::OffsetDateTime) -> String {
    let offset = value.offset();
    let suffix = if offset == UtcOffset::UTC {
        "Z".to_owned()
    } else {
        let minutes = offset.whole_minutes();
        let sign = if minutes < 0 { '-' } else { '+' };
        let minutes = minutes.unsigned_abs();
        format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    };

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{suffix}",
        value.year(),
        u8::from(value.month()),
        value.day(),
        value.hour(),
        value.minute(),
        value.second(),
        value.nanosecond() / 1_000_000,
    )
}

#[cfg(test)]
mod tests {
    use scoutly::{
        Headings, Image, ImageOccurrence, ImageSummary, Issue, IssueCode, IssueSummary,
        IssueTarget, Link, LinkOccurrence, LinkSummary, OpenGraph, OutputFormat, Page, Report,
        Severity, Summary, TargetType,
    };
    use time::{Date, Month, PrimitiveDateTime, Time, UtcOffset};

    use super::{audited_timestamp, format_report, format_text_report};

    fn timestamp() -> time::OffsetDateTime {
        PrimitiveDateTime::new(
            Date::from_calendar_date(2026, Month::August, 2).unwrap(),
            Time::from_hms_milli(12, 0, 0, 123).unwrap(),
        )
        .assume_utc()
    }

    #[test]
    fn json_is_pretty_and_does_not_escape_html() {
        let report = Report {
            url: "https://example.com/?q=<value>".into(),
            audited_at: timestamp(),
            summary: Summary::default(),
            issues: Vec::new(),
            pages: Vec::new(),
            links: Vec::new(),
            images: Vec::new(),
        };

        let output = format_report(&report, OutputFormat::Json).unwrap();

        assert!(output.starts_with("{\n  \"url\""));
        assert!(output.contains("<value>"));
        assert!(!output.ends_with('\n'));
    }

    #[test]
    fn text_groups_issues_and_deduplicates_occurrence_pages() {
        let link_url = "https://example.com/broken".to_owned();
        let image_url = "https://example.com/image.png".to_owned();
        let report = Report {
            url: "https://example.com/".into(),
            audited_at: timestamp(),
            summary: Summary {
                pages: 1,
                links: LinkSummary {
                    total: 1,
                    checked: 1,
                    broken: 1,
                    ..LinkSummary::default()
                },
                images: ImageSummary {
                    total: 1,
                    checked: 1,
                    invalid: 1,
                    ..ImageSummary::default()
                },
                issues: IssueSummary {
                    total: 3,
                    error: 1,
                    warning: 1,
                    info: 1,
                },
            },
            issues: vec![
                Issue {
                    code: IssueCode::BrokenLink,
                    severity: Severity::Error,
                    message: "Broken link".into(),
                    target: IssueTarget {
                        target_type: TargetType::Link,
                        url: link_url.clone(),
                    },
                },
                Issue {
                    code: IssueCode::TitleTooShort,
                    severity: Severity::Warning,
                    message: "Short title".into(),
                    target: IssueTarget {
                        target_type: TargetType::Page,
                        url: "https://example.com/".into(),
                    },
                },
                Issue {
                    code: IssueCode::ImageRedirect,
                    severity: Severity::Info,
                    message: "Image redirect".into(),
                    target: IssueTarget {
                        target_type: TargetType::Image,
                        url: image_url.clone(),
                    },
                },
            ],
            pages: vec![Page {
                url: "https://example.com/".into(),
                depth: 0,
                status_code: Some(200),
                content_type: Some("text/html".into()),
                title: None,
                description: None,
                headings: Headings::default(),
                images: Vec::new(),
                open_graph: OpenGraph::default(),
            }],
            links: vec![Link {
                url: link_url,
                result: scoutly::LinkResult {
                    kind: scoutly::ResultKind::Response,
                    status_code: Some(404),
                    final_url: None,
                    reason: None,
                },
                found_on: vec![
                    LinkOccurrence {
                        page_url: "https://example.com/".into(),
                        original_url: "/broken".into(),
                        element: "a".into(),
                        text: String::new(),
                    },
                    LinkOccurrence {
                        page_url: "https://example.com/".into(),
                        original_url: "/broken".into(),
                        element: "a".into(),
                        text: String::new(),
                    },
                ],
            }],
            images: vec![Image {
                url: image_url,
                result: scoutly::ImageResult {
                    kind: scoutly::ResultKind::Response,
                    status_code: Some(200),
                    final_url: None,
                    content_type: Some("image/png".into()),
                    reason: None,
                },
                found_on: vec![ImageOccurrence {
                    page_url: "https://example.com/".into(),
                    original_url: "/image.png".into(),
                    element: "img".into(),
                    attribute: "src".into(),
                    descriptor: None,
                    alt: None,
                }],
            }],
        };

        let output = format_text_report(&report);
        let mut malicious = report.clone();
        malicious.issues[0].message = "</h2><script>alert(1)</script>".into();
        malicious.images[0].found_on[0].page_url = "<img src=x> & 'test'".into();
        let html = format_report(&malicious, OutputFormat::Html).unwrap();
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("&lt;img src=x&gt; &amp; &#39;test&#39;"));
        assert!(!html.contains("<script"));
        assert_eq!(html.matches("<article>").count(), report.issues.len());
        assert_eq!(html.matches("Found on").count(), 2);

        for expected in [
            "Audited: 2026-08-02T12:00:00.123Z",
            "Issues: 3 total, 1 error, 1 warning, 1 info",
            "Errors (1)",
            "Warnings (1)",
            "Info (1)",
        ] {
            assert!(output.contains(expected), "missing {expected:?}:\n{output}");
        }

        assert_eq!(output.matches("Found on: https://example.com/").count(), 2);
    }

    #[test]
    fn timestamp_uses_milliseconds_and_numeric_offsets() {
        let offset = UtcOffset::from_hms(-5, -30, 0).unwrap();

        assert_eq!(
            audited_timestamp(timestamp().to_offset(offset)),
            "2026-08-02T06:30:00.123-05:30"
        );
    }
}
