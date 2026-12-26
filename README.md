# Scoutly

[![Latest release](https://img.shields.io/github/v/release/nelsonlaidev/scoutly)](https://github.com/nelsonlaidev/scoutly/releases/latest)
[![CI on main](https://img.shields.io/github/actions/workflow/status/nelsonlaidev/scoutly/ci.yml?branch=main&label=CI)](https://github.com/nelsonlaidev/scoutly/actions/workflows/ci.yml)
[![Test coverage on main](https://codecov.io/gh/nelsonlaidev/scoutly/branch/main/graph/badge.svg)](https://app.codecov.io/gh/nelsonlaidev/scoutly)

**Find broken links, missing images, and SEO issues from your terminal.**
Scoutly shows where a broken link appears and what the link says. Explore
results in the terminal, export JSON, or use the async Rust library.

[Install](#installation) · [Quick start](#quick-start) · [Configuration](#configuration) · [CI](#ci-checks) · [Rust](#rust-library)

<table>
  <tr>
    <td width="50%" align="center">
      <a href="docs/setup.png"><img src="docs/setup.png" alt="Scoutly setup with the local URL, page limit, concurrency, and rate limit"></a>
      <br><strong>Set crawl limits</strong>
    </td>
    <td width="50%" align="center">
      <a href="docs/running.png"><img src="docs/running.png" alt="A crawl in progress with the current URL and recent requests"></a>
      <br><strong>Track progress</strong>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="docs/overview.png"><img src="docs/overview.png" alt="Overview of three pages, two errors, and one broken link"></a>
      <br><strong>Review issues</strong>
    </td>
    <td width="50%" align="center">
      <a href="docs/broken-link.png"><img src="docs/broken-link.png" alt="Link details showing HTTP 404 for /broken and the Old API reference link on the home page"></a>
      <br><strong>Find the source</strong>
    </td>
  </tr>
</table>

Scoutly v0.6.0 in Ghostty on macOS. [Run the demo](#reproduce-the-demo) or
select a screenshot to enlarge it.

## Installation

Choose one installation method or [download a prebuilt binary](https://github.com/nelsonlaidev/scoutly/releases/latest)
for Linux, macOS, or Windows.

| Method | Command |
| --- | --- |
| Homebrew on macOS or Linux | `brew install --cask nelsonlaidev/tap/scoutly` |
| [npm](https://www.npmjs.com/package/@nelsonlaidev/scoutly) with Node.js 14.14+ | `npm install --global @nelsonlaidev/scoutly` |
| [Cargo](https://crates.io/crates/scoutly) with Rust 1.96+ | `cargo install scoutly --locked` |

Run `scoutly --version` to check your installation.

> [Scoutly v0.6.0](https://github.com/nelsonlaidev/scoutly/releases/tag/v0.6.0)
> supports text and JSON reports. HTML export, `--fail-on`, `--baseline`, and
> the [additional SEO rules](#additional-seo-rules) require a [build from main](#development).

<details>
<summary>Prerelease builds</summary>

Beta builds use separate Homebrew and npm channels. Choose one of the following
commands to try a beta. For Cargo, specify an exact prerelease version.

```sh
brew install --cask nelsonlaidev/tap/scoutly@beta
npm install --global @nelsonlaidev/scoutly@beta
cargo install scoutly --version 0.6.0-beta.1 --locked
```

[GitHub releases](https://github.com/nelsonlaidev/scoutly/releases) list the
available tags and archives. A beta can predate the latest stable release.

</details>

## Quick start

```sh
scoutly example.com
```

Replace `example.com` with your site. Scoutly uses HTTPS by default.
For a local HTTP server, include `http://` in the URL.

| Task | Command |
| --- | --- |
| Open the interactive terminal interface | `scoutly` |
| Limit a first scan to 25 pages and 2 requests per second | `scoutly example.com --max-pages 25 --rate-limit 2` |
| Save a machine-readable report | `scoutly example.com --format json > audit.json` |
| Show all options | `scoutly --help` |

By default, Scoutly respects robots.txt, discovers pages from sitemaps, and
crawls up to 500 pages on the same origin. It checks external links and images
referenced by those pages without crawling external sites. Scoutly reads HTML
without running JavaScript. Image checks cover HTTP status and content type. See
[audit behavior](#audit-behavior) for limits and redirect handling.

### Reproduce the demo

One broken link can produce two findings. In the [demo site](tests/fixtures/site/index.html),
`/broken` returns 404. The link check points to **Old API reference** on the
home page so you know where to make the fix.

<details>
<summary>Run the local example and compare the output</summary>

From a [Scoutly checkout](#development), serve the two-page fixture with
Python 3 in one terminal.

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory tests/fixtures/site
```

In another terminal, run `scoutly http://127.0.0.1:8765 --no-config`.
The end of the report should match this output.

```text
Errors (2)
- Page returned HTTP 404 [page-http-error]
  Page: http://127.0.0.1:8765/broken
- Broken link: http://127.0.0.1:8765/broken (HTTP 404) [broken-link]
  Link: http://127.0.0.1:8765/broken
  Found on: http://127.0.0.1:8765/
```

To find the link in the screenshots, run `scoutly --no-config --rate-limit 2`,
enter `http://127.0.0.1:8765`, and select **Run audit**. Press **4** for
**Links** and select `/broken`. On a narrow terminal, press **Enter** for
details. Look under **Found on** for the referring page and link text.
Stop the Python server with `Ctrl+C` when finished.

</details>

## CLI

With a target URL, Scoutly writes the report to stdout and errors and progress
to stderr. Use `--progress never` to suppress progress. Pressing `Ctrl+C`
cancels pending requests, discards the partial report, and exits with status 130.

Without a URL, Scoutly opens the [TUI](#tui) with settings from the config file
and CLI flags. Both stdin and stdout must be terminals. For example,
`scoutly --max-depth 2 --max-pages 100 --concurrency 10` opens a prefilled form.

### TUI

| Key | Action |
| --- | --- |
| `Tab`, `Shift+Tab` | Move between setup fields |
| `Enter` | Advance to the next field or submit the form |
| `Space` | Toggle a setting |
| `1` through `5` | Open Overview, Issues, Pages, Links, or Images |
| `/`, `f` | Search the list or cycle through filters |
| `Tab` in results | Switch between the list and details |
| Arrow keys, `Page Up`, `Page Down` | Navigate tabs, lists, and details |
| `Enter`, `Esc` | Open or close details in a narrow terminal |
| `n`, `q` | Start another audit with the same settings or quit |

The TUI needs at least 70 columns and 20 rows. At 100 columns it shows the
list and details side by side. You can click fields, tabs, summary cards, and
rows, scroll with the mouse wheel, and drag scrollbars.

During an audit, the activity pane keeps the last 200 entries. Scroll up to
pause automatic scrolling or return to the bottom to resume. `Ctrl+C` cancels
the audit and keeps the form ready for another run. On other screens it exits.
Use the CLI with a URL to save a report. Closing the TUI leaves stdout empty.

## Configuration

Save a file named `scoutly.toml` in the directory where you run Scoutly.
This example limits the crawl and enables two advisory checks.

```toml
max_depth = 2
max_pages = 100
rate_limit = 5
concurrency = 10

[rules]
title_too_short = "warning"
meta_description_too_short = "warning"
broken_link = "error"
```

CLI flags override file settings, which override defaults. Use
`--config ./audit.toml` to select a file or `--no-config` to skip discovery.

<details>
<summary>File discovery and default settings</summary>

Scoutly looks for one file in the current directory with a base name of
`scoutly.config`, `scoutly`, or `.scoutly` and a `.json`, `.yaml`, `.yml`, or
`.toml` extension. Multiple matches are an error. Scoutly rejects unknown or
duplicate fields, null values, unknown rules, invalid levels, and multiple
documents.

| Setting and default | Meaning |
| --- | --- |
| `max_depth`<br>`10` | Maximum link depth from the starting page |
| `max_pages`<br>`500` | Maximum pages to crawl |
| `concurrency`<br>`20` | Maximum concurrent checks |
| `rate_limit`<br>`0` | Global requests per second, with zero disabling the limit |
| `timeout`<br>`30000` | Request timeout in milliseconds |
| `max_redirects`<br>`10` | Maximum redirects per request |
| `user_agent`<br>`scoutly/<version>` | CLI request user agent |
| `respect_robots`<br>`true` | Apply robots.txt policies when crawling |
| `sitemaps`<br>`true` | Discover pages from XML sitemaps |
| `max_sitemap_documents`<br>`1000` | Maximum sitemap documents to fetch |
| `images`<br>`true` | Check discovered images |
| `keep_fragments`<br>`false` | Preserve fragments in crawl URLs |
| `ignore_redirects`<br>`false` | Suppress redirect findings for links and images |
| `format`<br>`"text"` | Report format |
| `progress`<br>`"auto"` | Progress display mode, also accepts `"always"` or `"never"` |

</details>

### Rules

Set each rule to `off`, `info`, `warning`, or `error`. Rule names use snake case
in configuration and kebab case in reports. Levels affect reporting and
[CI thresholds](#ci-checks). Resource checks still run when a rule is off.
Setting `ignore_redirects = true` suppresses both redirect rules even if
explicitly enabled.

<details>
<summary>All 25 rules and their default levels in v0.6.0</summary>

- **Error** `missing_title`, `missing_meta_description`, `page_crawl_failed`, `page_http_error`, `broken_link`, `invalid_image_url`, `broken_image`, `invalid_image_content_type`
- **Warning** `missing_image_alt`, `missing_h1`, `multiple_h1`, `link_check_blocked`, `image_check_blocked`
- **Info** `redirect`, `image_redirect`
- **Off** `title_too_short`, `title_too_long`, `meta_description_too_short`, `meta_description_too_long`, `thin_content`, `missing_og_title`, `missing_og_description`, `missing_og_image`, `missing_og_url`, `missing_og_type`

</details>

### Additional SEO rules

A [build from main](#development) includes five more rules, all off by default.
To try them, save this as `scoutly.toml` or merge the entries into your existing
`[rules]` table.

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
  pages marked noindex, and pages with conflicting canonicals or a canonical
  pointing elsewhere.
  Shared titles can be intentional, for example across localized pages.

### Page scope and local rule ignores

Use path prefixes to focus the crawl on one section of a site.

```sh
scoutly https://example.com/docs --include-path /docs --exclude-path /docs/archive
scoutly https://example.com/docs --include-path /docs --include-path /about
```

Repeat either flag for more paths. Each flag replaces its corresponding config
list. An omitted flag preserves the file setting. An empty inclusion list allows
all paths. Exclusions always win. If the starting URL falls outside the scope,
Scoutly stops before making any requests.

Prefixes match whole path segments. Both `/docs` and `/docs/` match
`/docs/guide`. Neither matches `/docs-old`. Use `/` for every path.
Matching is case-sensitive and uses percent-decoded paths. Query strings and
fragments in URLs are ignored. Scoutly does no extra normalization of dot
segments or repeated slashes. Prefixes must start with `/` and cannot contain
queries, fragments, or wildcards. Globs and regular expressions are unsupported.

**Path filters limit crawling and SEO analysis.** Scoutly still checks links
and images referenced by in-scope pages, including those outside the scope.
Out-of-scope pages are not explored and do not consume discovery slots.
Robots and sitemap documents remain accessible under existing crawl policies.
Page URLs inside sitemaps are filtered before counting toward the page limit.
Redirects retain existing HTTP and robots policies. An out-of-scope destination
may be requested, but its HTML is not analyzed or explored. Actual HTTP errors
are still reported. An initial page redirecting out of scope fails the audit.

Use `ignore_rules` to suppress specific findings by target URL prefix.
In TOML, place `include_paths` and `exclude_paths` before the first table header.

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
must match after normalizing host names and default ports. Paths use the same
prefix rules as page scope. Queries and fragments in issue targets are ignored.
Ignores match the reported target URL. The redirect destination and the referring
page do not affect the match. Multiple entries combine, and cannot re-enable
globally disabled rules or override `ignore_redirects`.

Ignored findings are removed from the issue list and issue counts. Raw pages,
link/image results, occurrences, and resource statistics remain intact. A broken
link can still appear in the Links view and broken-link total even when its
`broken_link` finding is suppressed.

JSON and YAML support the same `include_paths`, `exclude_paths`, and
`ignore_rules` lists. Library callers can set `Options::include_paths`,
`Options::exclude_paths`, and `Options::ignore_rules`. The TUI shows loaded
settings above the Run audit button and preserves them across cancellation,
retries, and new audits. Edit these settings in CLI arguments or the config
file. The TUI displays these settings as read-only.

## CI checks

Use a [build from main](#development) to fail a job when a new error appears.
First save a JSON report from a known good deployment. Then compare a later
deployment at the same URL against that file.

```sh
# Before deployment
./target/release/scoutly example.com --format json > previous.json

# After deployment
./target/release/scoutly example.com --format json \
  --fail-on error --baseline previous.json > current.json
```

Both JSON reports contain all findings. Keep the files separate so shell
redirection cannot erase the baseline. To share the results offline, run an
audit with `./target/release/scoutly example.com --format html > audit.html`.
The HTML report includes the referring pages for link and image issues.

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

The [composite action](action.yml) can run a pinned release or a local build.
Choose a CLI version that supports the flags you plan to use.

<details>
<summary>Run a checkout of Scoutly and save the report even when findings fail the job</summary>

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

</details>

In another project, pin the action to a commit that contains `action.yml`.
This step runs a report-only audit using v0.6.0.

```yaml
- uses: nelsonlaidev/scoutly@6a997b02739dd903a5e409264965d9e96b05b44f
  id: audit
  with:
    version: "0.6.0"
    target: https://example.com
```

Use an exact `version` without the `v` prefix to download a release archive
and verify its SHA-256 checksum. Linux (glibc) and macOS runners support
x86-64 and ARM64. Use `version: local` to run the executable on `PATH`.

Optional inputs include `config`, `fail-on`, and `baseline`. Both file paths
are relative to the workspace unless absolute. The action returns the CLI
status, exposes it as `exit-code`, and sets `report-path` when a report is
available. It requires no publishing credentials.

## Rust library

The [Rust API](https://docs.rs/scoutly/latest/scoutly/) exposes the same audit
engine used by the CLI. Start with `Options::default()` and override the limits
you need.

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
snapshots. Closing the receiver cancels the audit with
`AuditError::ProgressClosed`. Dropping the audit future cancels in-flight
work without returning a partial report. On `main`, concurrent checks emit
progress in completion order while the report preserves discovery order.

The JSON representation of `Report` uses stable snake_case field names.

## Audit behavior

- Crawling follows same-origin HTTP(S) links from `<a>` and `<iframe>` elements
  in deterministic breadth-first order. An initial redirect establishes the
  effective crawl origin, whose robots.txt policy and sitemaps are then used.
- External links are checked but never crawled.
- robots.txt is respected by default. A 4xx response for robots.txt allows
  crawling. If Scoutly cannot determine the policy, it stops with an error.
- XML sitemap indexes, URL sets, namespaces, and gzip documents are supported.
  Sitemap-only pages are recorded at depth `-1`.
- Link and image requests are deduplicated by fragment-free URL, including
  resources that appear as both a link and an image.
- Image discovery covers `img src`, `img srcset`, `picture source srcset`, and
  `og:image`.
- Image checks inspect HTTP status and `Content-Type`. Scoutly does not decode
  images or inspect their dimensions.

HTML responses are limited to 10 MiB, robots.txt to 512 KiB, and decompressed
sitemap documents to 50 MiB and 50,000 entries.

## Development

Build the current `main` branch with Rust 1.96 or newer. This leaves any
installed version of Scoutly in place.

```sh
git clone https://github.com/nelsonlaidev/scoutly.git
cd scoutly
cargo build --release --locked
./target/release/scoutly --help
```

Use [just](https://github.com/casey/just) to run the development checks.
The coverage recipe needs `cargo-llvm-cov`. CI also uses `cargo-audit` and
cargo-dist.

```sh
just build
just fmt
just lint
just check
just test
just test-cover
just docs
```

Tests use deterministic local HTTP servers and do not depend on public
websites. CI checks formatting, Clippy with warnings denied, documentation,
the Rust 1.96 MSRV, native tests on Linux, macOS, and Windows, dependency
advisories, crate packaging, cargo-dist release planning, and
Rust coverage.

The npm installer and package are generated by cargo-dist and published by the
[reusable release workflow](.github/workflows/publish-npm.yml).

### Local benchmark

After building with `--release`, run `python3 scripts/benchmark.py` on macOS
or Linux. Linux requires GNU time. The [benchmark script](scripts/benchmark.py)
serves a local site with links from the home page to every other page.
All pages reference one shared image. Each run starts a new CLI process,
disables robots and sitemaps, and writes JSON.

These are medians of three runs per row on an Apple M4 Max with 36 GiB of
memory running macOS 27.2.1. Time includes process startup and output.
The limit is the `--concurrency` setting. GETs count requests per run and RSS
is the peak resident memory of the CLI process. These results describe a
loopback server with small responses. Network latency and page sizes will
affect real sites.

| Pages | Limit | GETs | Time | RSS |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 1 | 200 | 46 ms | 11.7 MiB |
| 100 | 10 | 200 | 31 ms | 12.3 MiB |
| 500 | 1 | 1,000 | 158 ms | 14.7 MiB |
| 500 | 10 | 1,000 | 118 ms | 15.5 MiB |

## License

[MIT License](LICENSE) © Nelson Lai
