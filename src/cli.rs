use std::collections::HashMap;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use crossterm::terminal;
use scoutly::{
    AuditError, Config, ConfigError, ConfigLoadOptions, ConfigOverrides, ConfigValidationError,
    OutputFormat, ProgressMode, Report, Severity, audit, load_config, resolve_config,
};
use thiserror::Error;
use tokio::sync::mpsc;

use crate::cli_progress::{ProgressDisplay, REFRESH_INTERVAL};
use crate::output::{OutputError, format_report};
use crate::tui::{TuiError, run as run_tui};

const PROGRESS_CHANNEL_CAPACITY: usize = 64;
const DEFAULT_TERMINAL_WIDTH: usize = 80;

#[derive(Debug, Parser)]
#[command(
    name = "scoutly",
    about = "A fast website auditing tool.",
    version = env!("CARGO_PKG_VERSION")
)]
pub(crate) struct Cli {
    /// The website target URL to audit.
    target: Option<String>,

    /// Exit with status 3 for issues at or above this severity.
    #[arg(long, value_enum, requires = "target")]
    fail_on: Option<FailOn>,

    /// Compare against a previous JSON report and fail only on regressions.
    #[arg(long, requires = "fail_on", value_name = "FILE")]
    baseline: Option<PathBuf>,

    /// Path to a Scoutly config file.
    #[arg(long, conflicts_with = "no_config")]
    config: Option<PathBuf>,

    /// Disable automatic config discovery.
    #[arg(long)]
    no_config: bool,

    /// Maximum depth to crawl.
    #[arg(long)]
    max_depth: Option<u32>,

    /// Maximum number of pages to crawl.
    #[arg(long)]
    max_pages: Option<usize>,

    /// Keep URL fragments when crawling.
    #[arg(long, overrides_with = "no_keep_fragments")]
    keep_fragments: bool,

    /// Do not keep URL fragments when crawling.
    #[arg(long, overrides_with = "keep_fragments")]
    no_keep_fragments: bool,

    /// Do not report redirects as issues.
    #[arg(long, overrides_with = "no_ignore_redirects")]
    ignore_redirects: bool,

    /// Report redirects as issues.
    #[arg(long, overrides_with = "ignore_redirects")]
    no_ignore_redirects: bool,

    /// Maximum HTTP requests per second.
    #[arg(long)]
    rate_limit: Option<f64>,

    /// Respect robots.txt crawl rules.
    #[arg(long, overrides_with = "no_respect_robots")]
    respect_robots: bool,

    /// Ignore robots.txt crawl rules.
    #[arg(long, overrides_with = "respect_robots")]
    no_respect_robots: bool,

    /// Discover pages from XML sitemaps.
    #[arg(long, overrides_with = "no_sitemaps")]
    sitemaps: bool,

    /// Do not discover pages from XML sitemaps.
    #[arg(long, overrides_with = "sitemaps")]
    no_sitemaps: bool,

    /// Check discovered images.
    #[arg(long, overrides_with = "no_images")]
    images: bool,

    /// Do not check discovered images.
    #[arg(long, overrides_with = "images")]
    no_images: bool,

    /// Maximum sitemap documents to fetch.
    #[arg(long)]
    max_sitemap_documents: Option<usize>,

    /// Request timeout in milliseconds.
    #[arg(long)]
    timeout: Option<u64>,

    /// Maximum number of redirects per request.
    #[arg(long)]
    max_redirects: Option<u32>,

    /// User-Agent header sent with requests.
    #[arg(long)]
    user_agent: Option<String>,

    /// Maximum number of concurrent page crawls, link checks, and image checks.
    #[arg(long)]
    concurrency: Option<usize>,

    /// Crawl only this path prefix (repeatable); referenced resources are still checked.
    #[arg(long = "include-path", value_name = "INCLUDE_PATH")]
    include_paths: Vec<String>,

    /// Do not crawl this path prefix (repeatable); referenced resources are still checked.
    #[arg(long = "exclude-path", value_name = "EXCLUDE_PATH")]
    exclude_paths: Vec<String>,

    /// Output format.
    #[arg(long, value_enum)]
    format: Option<OutputFormat>,

    /// Progress display mode.
    #[arg(long, value_enum)]
    progress: Option<ProgressMode>,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum FailOn {
    Error,
    Warning,
}

impl FailOn {
    fn triggered(self, report: &Report, baseline: Option<&Report>) -> bool {
        let warnings = matches!(self, Self::Warning);
        let counts = &report.summary.issues;
        if counts.error == 0 && (!warnings || counts.warning == 0) {
            return false;
        }
        let Some(previous) = baseline else {
            return true;
        };

        // Compare cumulative counts at each severity so duplicate findings
        // and escalations are independent of report order.
        let mut available = HashMap::new();
        for issue in &previous.issues {
            let key = (issue.code, issue.target.target_type, &issue.target.url);
            let (errors, actionable) = available.entry(key).or_insert((0usize, 0usize));
            *errors += usize::from(issue.severity == Severity::Error);
            *actionable += usize::from(issue.severity != Severity::Info);
        }
        for issue in &report.issues {
            let key = (issue.code, issue.target.target_type, &issue.target.url);
            let (errors, actionable) = available.entry(key).or_default();
            if issue.severity == Severity::Error {
                if *errors == 0 {
                    return true;
                }
                *errors -= 1;
            }
            if warnings && issue.severity != Severity::Info {
                if *actionable == 0 {
                    return true;
                }
                *actionable -= 1;
            }
        }
        false
    }
}

impl Cli {
    fn resolve(self) -> Result<(Option<String>, Config), CliError> {
        let loaded = load_config(ConfigLoadOptions {
            directory: None,
            config_path: self.config,
            disable_discovery: self.no_config,
            version: env!("CARGO_PKG_VERSION").to_owned(),
        })?;

        let resolved = resolve_config(
            loaded.base,
            ConfigOverrides {
                max_depth: self.max_depth,
                max_pages: self.max_pages,
                keep_fragments: bool_override(self.keep_fragments, self.no_keep_fragments),
                ignore_redirects: bool_override(self.ignore_redirects, self.no_ignore_redirects),
                rate_limit: self.rate_limit,
                respect_robots: bool_override(self.respect_robots, self.no_respect_robots),
                sitemaps: bool_override(self.sitemaps, self.no_sitemaps),
                images: bool_override(self.images, self.no_images),
                max_sitemap_documents: self.max_sitemap_documents,
                timeout: self.timeout,
                max_redirects: self.max_redirects,
                user_agent: self.user_agent,
                concurrency: self.concurrency,
                format: self.format,
                progress: self.progress,
                include_paths: (!self.include_paths.is_empty()).then_some(self.include_paths),
                exclude_paths: (!self.exclude_paths.is_empty()).then_some(self.exclude_paths),
                ..ConfigOverrides::default()
            },
        )?;

        Ok((self.target, resolved))
    }
}

fn bool_override(enabled: bool, disabled: bool) -> Option<bool> {
    if enabled {
        Some(true)
    } else if disabled {
        Some(false)
    } else {
        None
    }
}

#[derive(Debug, Error)]
pub(crate) enum CliError {
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error(transparent)]
    InvalidConfiguration(#[from] ConfigValidationError),

    #[error(transparent)]
    Audit(#[from] AuditError),

    #[error(transparent)]
    Output(#[from] OutputError),

    #[error("read baseline {path}: {source}")]
    ReadBaseline { path: PathBuf, source: io::Error },

    #[error("invalid baseline {path}, expected a Scoutly JSON report: {source}")]
    InvalidBaseline {
        path: PathBuf,
        source: serde_json::Error,
    },

    #[error("baseline must use the same start URL as this audit ({0})")]
    BaselineTarget(String),

    #[error("baseline summary is inconsistent with its findings, regenerate the JSON report")]
    BaselineSummary,

    #[error("listen for interrupt: {0}")]
    Interrupt(#[source] io::Error),

    #[error("write progress display: {0}")]
    Progress(#[source] io::Error),

    #[error("write audit report: {0}")]
    Report(#[source] io::Error),

    #[error("TUI requires a terminal; pass a target URL for non-interactive mode")]
    TuiRequiresTerminal,

    #[error(transparent)]
    Tui(TuiError),

    #[error("audit canceled")]
    Cancelled,
}

impl CliError {
    pub(crate) const fn exit_code(&self) -> u8 {
        if matches!(self, Self::Cancelled) {
            130
        } else {
            1
        }
    }
}

pub(crate) async fn run(mut cli: Cli) -> Result<ExitCode, CliError> {
    let fail_on = cli.fail_on;
    let baseline_path = cli.baseline.take();
    let (target, config) = cli.resolve()?;
    let Some(target) = target else {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(CliError::TuiRequiresTerminal);
        }

        return run_tui(config.into_audit_options())
            .await
            .map(|()| ExitCode::SUCCESS)
            .map_err(|error| {
                if matches!(error, TuiError::Cancelled) {
                    CliError::Cancelled
                } else {
                    CliError::Tui(error)
                }
            });
    };

    let baseline = if let Some(path) = baseline_path {
        let data = std::fs::read(&path).map_err(|source| CliError::ReadBaseline {
            path: path.clone(),
            source,
        })?;
        let report: Report = serde_json::from_slice(&data)
            .map_err(|source| CliError::InvalidBaseline { path, source })?;
        let start = scoutly::parse_target(&target).map_err(AuditError::InvalidTarget)?;
        if report.url != start.as_str() {
            return Err(CliError::BaselineTarget(start.to_string()));
        }
        if report.summary
            != scoutly::Summary::calculate(
                &report.pages,
                &report.links,
                &report.images,
                &report.issues,
            )
        {
            return Err(CliError::BaselineSummary);
        }
        Some(report)
    } else {
        None
    };

    let stdout = io::stdout();
    let stderr = io::stderr();
    let stderr_is_terminal = stderr.is_terminal();
    let width = if stderr_is_terminal {
        terminal::size()
            .ok()
            .map_or(DEFAULT_TERMINAL_WIDTH, |(width, _)| {
                usize::from(width).max(1)
            })
    } else {
        DEFAULT_TERMINAL_WIDTH
    };
    let mut stdout = stdout.lock();
    let mut stderr = stderr.lock();

    let report = run_audit(
        &target,
        config,
        &mut stdout,
        &mut stderr,
        stderr_is_terminal,
        width,
    )
    .await?;

    if fail_on.is_some_and(|level| level.triggered(&report, baseline.as_ref())) {
        return Ok(ExitCode::from(3));
    }
    Ok(ExitCode::SUCCESS)
}

async fn run_audit(
    target: &str,
    config: Config,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
    stderr_is_terminal: bool,
    terminal_width: usize,
) -> Result<Report, CliError> {
    let progress_mode = config.progress;
    let format = config.format;
    let options = config.into_audit_options();
    let mut progress =
        ProgressDisplay::new(progress_mode, stderr, stderr_is_terminal, terminal_width);
    let (sender, mut receiver) = mpsc::channel(PROGRESS_CHANNEL_CAPACITY);
    let sender = progress.enabled().then_some(sender);
    let audit = audit(target, options, sender);
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(audit);
    tokio::pin!(interrupt);

    let mut ticker = tokio::time::interval(REFRESH_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let audit_result = loop {
        tokio::select! {
            result = &mut audit => break result,
            signal = &mut interrupt => {
                let result = signal.map_or_else(
                    |error| Err(CliError::Interrupt(error)),
                    |()| Err(CliError::Cancelled),
                );
                let _ = progress.close();
                return result;
            }
            _ = ticker.tick(), if progress.enabled() => {
                if let Err(error) = progress.refresh() {
                    let _ = progress.close();
                    return Err(CliError::Progress(error));
                }
            }
            Some(snapshot) = receiver.recv(), if progress.enabled() => {
                if let Err(error) = progress.update(snapshot) {
                    let _ = progress.close();
                    return Err(CliError::Progress(error));
                }
            }
        }
    };

    while let Ok(snapshot) = receiver.try_recv() {
        if let Err(error) = progress.update(snapshot) {
            let _ = progress.close();
            return Err(CliError::Progress(error));
        }
    }

    let report = match audit_result {
        Ok(report) => report,
        Err(error) => {
            let _ = progress.close();
            return Err(CliError::Audit(error));
        }
    };

    progress.close().map_err(CliError::Progress)?;

    let output = format_report(&report, format)?;

    writeln!(stdout, "{output}").map_err(CliError::Report)?;
    stdout.flush().map_err(CliError::Report)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Cli;

    #[test]
    fn unset_fields_preserve_file_values_and_repeatable_paths_replace_lists() {
        let directory = tempfile::tempdir().unwrap();
        let config_path = directory.path().join("scoutly.toml");

        std::fs::write(
            &config_path,
            "include_paths = [\"/old\"]\nexclude_paths = [\"/private\"]\n",
        )
        .unwrap();

        let cli = Cli::try_parse_from([
            "scoutly",
            "example.com/docs",
            "--config",
            config_path.to_str().unwrap(),
            "--include-path",
            "/docs",
            "--include-path",
            "/news,updates",
        ])
        .unwrap();

        let (target, config) = cli.resolve().unwrap();

        assert_eq!(target.as_deref(), Some("example.com/docs"));
        assert_eq!(config.include_paths, ["/docs", "/news,updates"]);
        assert_eq!(config.exclude_paths, ["/private"]);
    }

    #[test]
    fn paired_boolean_flags_preserve_presence_and_last_value() {
        let default = Cli::try_parse_from(["scoutly", "--no-config"]).unwrap();
        assert!(default.resolve().unwrap().1.respect_robots);

        let disabled = Cli::try_parse_from([
            "scoutly",
            "--no-config",
            "--respect-robots",
            "--no-respect-robots",
        ])
        .unwrap();
        assert!(!disabled.resolve().unwrap().1.respect_robots);

        let enabled = Cli::try_parse_from([
            "scoutly",
            "--no-config",
            "--no-respect-robots",
            "--respect-robots",
        ])
        .unwrap();
        assert!(enabled.resolve().unwrap().1.respect_robots);
    }

    #[test]
    fn config_selection_and_empty_values_are_rejected() {
        assert!(Cli::try_parse_from(["scoutly", "--config=scoutly.toml", "--no-config"]).is_err());
        assert!(Cli::try_parse_from(["scoutly", "--config="]).is_err());

        let empty_path = Cli::try_parse_from(["scoutly", "--include-path="]).unwrap();
        assert!(empty_path.resolve().is_err());
    }

    #[test]
    fn unsigned_flags_reject_negative_values_during_argument_parsing() {
        for flag in [
            "--max-depth",
            "--max-pages",
            "--max-sitemap-documents",
            "--timeout",
            "--max-redirects",
            "--concurrency",
        ] {
            assert!(
                Cli::try_parse_from(["scoutly", "--no-config", flag, "-1"]).is_err(),
                "{flag}"
            );
        }
    }
}
