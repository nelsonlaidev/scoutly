# Scoutly

Scoutly audits a website by crawling its HTML pages, analyzing common SEO
problems, and checking discovered links and images.

Scoutly provides a script-friendly CLI, a keyboard-driven terminal interface,
and an idiomatic asynchronous Rust library.

## Quick start

```sh
scoutly example.com
```

When Scoutly finds a broken link, **Found on** identifies the page to edit.
Here is an excerpt from the [local demo](tests/fixtures/site/index.html).

```text
- Broken link: http://127.0.0.1:8765/broken (HTTP 404) [broken-link]
  Link: http://127.0.0.1:8765/broken
  Found on: http://127.0.0.1:8765/
```

Run `scoutly` without arguments, enter the URL, and select **Run audit**.
Press **4** for Links and select the failing row to see the original link text.

![Scoutly Links view with the HTTP 404 selected and the referring page and anchor text in the detail pane](docs/broken-link.png)

To reproduce this example from a checkout, run
`python3 -m http.server 8765 --bind 127.0.0.1 --directory tests/fixtures/site`.
In a second terminal, run `cargo run --locked -- http://127.0.0.1:8765` for
the report or `cargo run --locked` for the interactive view.

Scoutly crawls same-origin HTML and checks referenced external links and images.
Path filters limit which pages it explores. It parses the HTML response
without running JavaScript. Image checks use HTTP status and content type.
See [configuration](#configuration), [crawl scope](#page-scope-and-local-rule-ignores),
and [CI checks](#ci-checks) for more control.

## Highlights

- Crawl same-origin HTML pages with configurable depth, page, concurrency, and
  request-rate limits.
- Find broken or redirected links and validate discovered images.
- Flag common SEO problems involving titles, meta descriptions, H1 headings,
  image alt text, thin content, and Open Graph metadata.
- Respect robots.txt rules and discover pages from XML and gzip sitemaps.
- Explore results interactively or export text, JSON, or offline HTML reports.

## Installation

Install Scoutly on macOS or Linux with Homebrew:

```sh
brew install --cask nelsonlaidev/tap/scoutly
```

Or install Scoutly on macOS, Linux, or Windows with npm and Node.js 14.14 or
newer:

```sh
npm install --global @nelsonlaidev/scoutly
```

Prebuilt archives for Linux, macOS, and Windows are available from the
[latest GitHub release](https://github.com/nelsonlaidev/scoutly/releases/latest).

Or install the CLI from crates.io with Rust 1.96 or newer:

```sh
cargo install scoutly --locked
```

### Prerelease builds

Prereleases use Semantic Versioning tags such as `v0.6.0-beta.1`. Install the
latest prerelease through the opt-in beta channels:

```sh
brew install --cask nelsonlaidev/tap/scoutly@beta
npm install --global @nelsonlaidev/scoutly@beta
```

GitHub publishes prerelease archives under the exact version tag. Cargo users
can install a specific prerelease directly:

```sh
cargo install scoutly --version 0.6.0-beta.1 --locked
```

Stable installations are never advanced to a prerelease automatically.

## CLI

Audit a website by passing its URL:

```sh
scoutly example.com
```

Scoutly defaults targets without a protocol to HTTPS. Pass an explicit
`http://` URL when auditing a site that does not support HTTPS.

Run Scoutly without a URL in an interactive terminal to open the full-screen
TUI:

```sh
scoutly
```

CLI flags and the discovered config file initialize the TUI fields:

```sh
scoutly --max-depth 2 --max-pages 100 --concurrency 10
```

When a URL is supplied, the final report is written to standard output, while
errors and optional progress remain on standard error.

```sh
scoutly https://example.com --max-depth 2 --max-pages 100
scoutly https://example.com --format json
scoutly https://example.com --progress never
```

Pressing `Ctrl+C` cancels every outstanding request, produces no partial
report, and exits with status 130. Inside the TUI, `Ctrl+C` cancels a running
audit without closing the interface; on other screens it exits normally.

Running without a URL when standard input or standard output is not attached
to a terminal fails instead of waiting for interactive input.

### CI checks

Use the CLI built from this checkout for the new flags and HTML format.
The v0.6.0 release predates these features.

```sh
scoutly example.com --format html > audit.html
scoutly example.com --format json > previous.json
scoutly example.com --format json --fail-on error --baseline previous.json > current.json
```

HTML reports open offline and include the referring pages for link and image
issues. JSON reports retain every finding, even when comparing against a
baseline. Keep the input and output files separate.

| Exit status | Meaning |
| --- | --- |
| 0 | Audit completed and no configured threshold was reached |
| 1 | Configuration, baseline, audit, or output error |
| 2 | Invalid command-line arguments |
| 3 | Completed report contains findings that meet the threshold |
| 130 | Audit interrupted with Ctrl+C |

By default, findings do not change the exit status. With a target URL, use
`--fail-on error` for errors or `--fail-on warning` for warnings and errors.
The check uses final severities after rule overrides and ignores. Scoutly
writes the report before returning status 3.

`--baseline FILE` requires `--fail-on` and a previous Scoutly JSON report
with the same normalized starting URL. Findings match by issue code, target
type, and target URL. Scoutly compares the error count per match and, for
`warning`, the combined warning and error count. This catches extra occurrences
and severity increases even when the order, messages, or timestamps change.
Resolved issues do not fail the check. Keep crawl scope and rules consistent
across runs. Expanding scope can introduce new findings, and shrinking it can
hide old ones. Reports do not record the full crawl configuration.

### GitHub Action

This example runs from a Scoutly checkout on a Linux runner with the project
toolchain. It saves the report even when findings fail the audit step.

```yaml
name: Website audit
on: workflow_dispatch
permissions:
  contents: read
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: |
          cargo build --locked
          echo "$PWD/target/debug" >> "$GITHUB_PATH"
      - uses: ./
        id: audit
        with:
          version: local
          target: https://example.com
          fail-on: error
      - uses: actions/upload-artifact@v7
        if: always() && steps.audit.outputs.report-path != ''
        with:
          name: scoutly-report
          path: ${{ steps.audit.outputs.report-path }}
```

For a separate project, pin `nelsonlaidev/scoutly` to a revision containing
`action.yml` in the `uses` field. Set `version` to an exact release number
without the `v` prefix to download and verify a release archive on Linux
(glibc) or macOS, x86-64 or ARM64. Choose a release that supports the flags
you use. For example, `version: 0.6.0` supports report-only audits.
`version: local` uses the executable on `PATH`.

Optional inputs include `config`, `fail-on`, and `baseline`. Both file paths
are relative to the workspace unless absolute. The action returns the CLI
status, exposes it as `exit-code`, and sets `report-path` when a report is
available. It requires no publishing credentials.

### TUI

The setup screen contains the target URL and every audit option in one
scrollable form. Use `Tab` or `Enter` to move forward, `Shift+Tab` to move back,
and `Space` to toggle settings. You can also click a field to focus it or click
a confirmation choice directly, and use the mouse wheel or drag the scrollbar
to move through the form. Submit or click the final `Run audit` button to start.

While an audit is running, Scoutly displays the active phase, elapsed time,
page and resource counters, the current URL, and the 200 most recent activity
entries. Scroll the recent activity pane with the mouse wheel or drag its
scrollbar; scrolling up pauses automatic following until you return to the
bottom. Cancelling or failing an audit keeps the configured fields available
for editing and retrying.

Completed reports include five views:

- `1`–`5`: Overview, Issues, Pages, Links, and Images
- `/`: search the current result list
- `f`: cycle the current tab's filters
- `Tab`: switch between list and detail panes
- Arrow keys and Page Up/Down: navigate tabs, results, and details
- `Enter`: open or close full-page details at widths below 100 columns
- `n`: configure another audit while preserving the previous fields
- `q`: leave the TUI

You can also click a result tab or overview summary card, focus the search
field, cycle the current filter, select a result row, or focus a result pane.
The mouse wheel scrolls the result list or the overview and detail pane under
the pointer, and each visible scrollbar can be dragged. At widths below 100
columns, clicking a row opens its details; press `Esc` to return to the list.

At widths of 100 columns or more, result lists and details appear side by side.
Widths from 70 to 99 columns use one pane at a time. Smaller terminals show a
resize prompt without discarding the current state. Reports remain in the
alternate-screen TUI and are not written to standard output when the TUI exits.

### Configuration

Scoutly automatically discovers one of the following files in the current
directory:

- `scoutly.config.{json,yaml,yml,toml}`
- `scoutly.{json,yaml,yml,toml}`
- `.scoutly.{json,yaml,yml,toml}`

Configuration keys and rule names use snake case. CLI flags override file
values, and file values override defaults.

```toml
max_depth = 2
max_pages = 100
keep_fragments = false
ignore_redirects = false
rate_limit = 5
respect_robots = true
sitemaps = true
images = true
max_sitemap_documents = 1000
timeout = 30000
max_redirects = 10
user_agent = "scoutly/custom"
concurrency = 20
format = "text"
progress = "auto"

[rules]
title_too_short = "warning"
meta_description_too_short = "warning"
broken_link = "error"
```

`timeout` is expressed in milliseconds. `rate_limit = 0` disables global
request rate limiting. Supported progress modes are `auto`, `always`, and
`never`. Rule levels are `off`, `info`, `warning`, and `error`; omitted rules
keep their built-in level. Unknown rule names and invalid levels are rejected.

The following advisory rules are disabled by default to keep initial scans
focused on high-confidence findings:

- `title_too_short`
- `title_too_long`
- `meta_description_too_short`
- `meta_description_too_long`
- `thin_content`
- `missing_og_title`
- `missing_og_description`
- `missing_og_image`
- `missing_og_url`
- `missing_og_type`

Five additional SEO rules are opt-in. This example enables them at suggested
levels.

```toml
[rules]
missing_canonical = "info"
invalid_canonical = "warning"
conflicting_canonical = "warning"
noindex = "info"
duplicate_title = "warning"
```

- Canonical checks read `<link rel="canonical">` in the document head. Relative
  URLs resolve against the document base. Missing tags may be intentional.
  Empty, unresolvable, non-HTTP(S), credential-bearing, fragment-bearing, or
  port-zero targets are invalid. Distinct valid destinations conflict.
  Repeating the same destination is allowed. Canonicals alone cause no requests.
- `noindex` detects `noindex` or `none` in generic robots meta tags. Agent-specific
  tags and HTTP headers are outside this check. Use local ignores for intentional
  exclusions such as staging or account pages.
- `duplicate_title` compares nonblank titles after collapsing whitespace and
  lowercasing. It reports each matching page in discovery order, counting a
  final URL once across redirects and fragments. It skips non-2xx pages,
  pages marked noindex, and pages with conflicting canonicals or a canonical\n  pointing elsewhere.
  Shared titles can be intentional, for example across localized pages.

The enabled defaults are:

- Error: `missing_title`, `missing_meta_description`, `page_crawl_failed`,
  `page_http_error`, `broken_link`, `invalid_image_url`, `broken_image`, and
  `invalid_image_content_type`
- Warning: `missing_image_alt`, `missing_h1`, `multiple_h1`,
  `link_check_blocked`, and `image_check_blocked`
- Info: `redirect` and `image_redirect`

Every name above can be used as a rule key. Reported issue codes remain
kebab-case for compatibility. Changing a rule only controls
issue reporting and severity; it does not skip crawling or resource checks.
`ignore_redirects` continues to suppress both `redirect` and `image_redirect`,
even when those rules are explicitly enabled.

Use an explicit file or disable discovery:

```sh
scoutly https://example.com --config ./audit.toml
scoutly https://example.com --no-config
```

Discovery fails when more than one conventional config file exists. JSON,
YAML, and TOML parsing is strict: unknown fields, duplicate fields, null
values, and multiple documents are rejected.

### Page scope and local rule ignores

Limit page crawling to selected path prefixes:

```sh
scoutly https://example.com/docs --include-path /docs --exclude-path /docs/archive
scoutly https://example.com/docs --include-path /docs --include-path /about
```

Each flag accepts one path and can be repeated. CLI values replace the entire
corresponding config list; omitted flags preserve file settings. Empty config
arrays clear lists. An empty inclusion list allows all paths, and exclusions
always win. The starting URL must be in scope; an out-of-scope start fails before
any network requests. Choose a starting page within the included paths.

Prefixes match path segments: `/docs` and `/docs/` match `/docs` and its children,
but not `/docs-old`. `/` matches every path. Matching is case-sensitive, uses
percent-decoded URL paths, and ignores query strings and fragments. Scoutly does
not additionally collapse dot segments or repeated slashes. Prefixes must be
rooted URL paths without queries, fragments, or wildcards; glob and regular
expression matching are not supported.

Scope controls page crawling and SEO analysis, not all HTTP requests. Links and
images referenced by in-scope pages are still checked, even outside the page
scope. Out-of-scope pages are not explored and do not consume discovery slots.
Robots and sitemap documents remain accessible under existing crawl policies;
page URLs inside sitemaps are filtered before counting toward the page limit.
Redirects retain existing HTTP and robots policies: an out-of-scope destination
may be requested, but its HTML is not analyzed or explored. Actual HTTP errors
are still reported. An initial page redirecting out of scope fails the audit.

Suppress particular findings for an issue target's URL prefix using a config file:

```toml
include_paths = ["/docs"]
exclude_paths = ["/docs/archive"]

[[ignore_rules]]
url_prefix = "https://example.com/docs/legacy"
rules = ["missing_meta_description"]

[[ignore_rules]]
url_prefix = "https://external.example/old"
rules = ["broken_link"]
```

Each ignore requires an absolute HTTP(S) URL without credentials, query strings,
fragments, or wildcards, and at least one known snake_case rule name. Origins
must match after normalizing host names and default ports; paths use the same
prefix rules as page scope. Queries and fragments in issue targets are ignored.
Ignores match the reported target URL, not a redirect destination or the page
referencing a link or image. Multiple entries combine, and cannot re-enable
globally disabled rules or override `ignore_redirects`.

Ignored findings are removed from the issue list and issue counts. Raw pages,
link/image results, occurrences, and resource statistics remain intact: a broken
link can still appear in the Links view and broken-link total even when its
`broken_link` finding is suppressed.

JSON and YAML support the same `include_paths`, `exclude_paths`, and
`ignore_rules` lists. Library callers can set `Options::include_paths`,
`Options::exclude_paths`, and `Options::ignore_rules`. The TUI shows loaded
settings above the Run audit button and preserves them across cancellation,
retries, and new audits. Edit these settings in CLI arguments or the config
file; the TUI does not provide a scope or ignore editor.

## Rust library

Start with `Options::default()`, change the desired values, and await `audit`:

```rust
use scoutly::{Options, audit};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = Options {
        max_depth: 2,
        max_pages: 100,
        ..Options::default()
    };
    let report = audit("https://example.com", options, None).await?;

    println!("{} issues", report.summary.issues.total);
    Ok(())
}
```

Pass a Tokio `mpsc::Sender<Progress>` as the third argument to receive progress
snapshots. Concurrent checks emit progress in completion order while the final
report preserves discovery order. Closing the receiver cancels the audit with
`AuditError::ProgressClosed`; dropping the audit future cancels in-flight work
without returning a partial report.

The JSON representation of `Report` uses stable snake_case field names.

## Audit behavior

- Crawling follows same-origin HTTP(S) links from `<a>` and `<iframe>` elements
  in deterministic breadth-first order. An initial redirect establishes the
  effective crawl origin, whose robots.txt policy and sitemaps are then used.
- External links are checked but never crawled.
- robots.txt is respected by default. A missing 4xx robots file allows
  crawling; failures that prevent determining the policy stop the audit with
  an error rather than producing an empty report.
- XML sitemap indexes, URL sets, namespaces, and gzip documents are supported.
  Sitemap-only pages are recorded at depth `-1`.
- Link and image requests are deduplicated by fragment-free URL, including
  resources that appear as both a link and an image.
- Image discovery covers `img src`, `img srcset`, `picture source srcset`, and
  `og:image`.
- Image checks inspect HTTP status and `Content-Type`; they do not decode image
  contents or inspect dimensions.

HTML responses are limited to 10 MiB, robots.txt to 512 KiB, and decompressed
sitemap documents to 50 MiB and 50,000 entries.

## Development

Development requires Rust 1.96 or newer and
[just](https://github.com/casey/just). `cargo-llvm-cov`, `cargo-audit`, and
cargo-dist are used by the corresponding CI and release checks.

```sh
git clone https://github.com/nelsonlaidev/scoutly.git
cd scoutly
just build
just fmt
just lint
just test
just test-cover
just docs
```

### Local benchmark

Run `cargo build --release --locked` followed by `python3 scripts/benchmark.py`
on macOS or Linux with GNU time on Linux. The loopback server links the home
page to every other page. All pages reference one shared image. Each run
starts a new CLI process, disables robots and sitemaps, and writes JSON.

These are medians of three runs per row on an Apple M4 Max with 36 GiB of
memory running macOS 27.2.1. Time includes process startup and output.
Peak RSS measures the CLI process. The server, connection setup, and small
synthetic responses make these results specific to this fixture.

| Pages | Concurrency | Requests per run | Elapsed | Peak RSS |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 1 | 200 | 46 ms | 11.7 MiB |
| 100 | 10 | 200 | 31 ms | 12.3 MiB |
| 500 | 1 | 1,000 | 158 ms | 14.7 MiB |
| 500 | 10 | 1,000 | 118 ms | 15.5 MiB |

Tests use deterministic local HTTP servers and do not depend on public
websites. CI checks formatting, Clippy with warnings denied, documentation,
the Rust 1.96 MSRV, native tests on Linux, macOS, and Windows, dependency
advisories, crate packaging, cargo-dist release planning, and
Rust coverage.

The npm installer and package are generated by cargo-dist and published by the
reusable release workflow; there is no source-controlled `npm/` directory to
maintain.
