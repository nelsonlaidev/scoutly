# Repository Guidelines

## Project Structure & Module Organization

- `src/lib.rs` exposes the asynchronous audit library and stable caller-facing types. Implementation modules under `src/` own crawling, transport, parsing, configuration, rules, progress, and report construction.
- `src/main.rs` and the binary-only `src/cli*.rs`, `src/output.rs`, and `src/tui/` modules own the executable, stream routing, signal handling, report formatting, and terminal interface.
- Unit tests live beside the Rust code in `#[cfg(test)]` modules. Library integration tests live in `tests/integration/`, executable end-to-end tests in `tests/e2e/`, shared test support in `tests/common/`, and deterministic fixtures in `tests/fixtures/`. Shared unit-test HTTP support remains in `src/test_server.rs` when crate-private access is required.
- `Cargo.toml`, `Cargo.lock`, and `rust-toolchain.toml` define the package and toolchain requirements. Development recipes live in `justfile`, and CI/release automation in `.github/workflows/`.
- cargo-dist generates the npm installer and package during release; there is no source-controlled `npm/` directory.
- `../scoutly-dev/` is an optional checkout of the private `scoutly-dev` repository for internal development plans and notes. Keep its contents out of this repository. If the directory is missing, silently skip it without creating or cloning it.

## Build, Test, and Development Commands

- `just build` compiles the library and CLI with the locked dependency graph.
- `just run https://example.com --progress never` runs the crawler locally.
- `just test` runs the locked Rust test suite.
- `just test-integration` runs the public library integration suite.
- `just test-e2e` runs the executable end-to-end suite.
- `just test-cover` writes `lcov.info` through `cargo llvm-cov`.
- `just fmt` applies rustfmt to all targets.
- `just lint` runs Clippy for all targets and features with warnings denied.
- `just docs` builds library documentation with warnings denied.
- The equivalent raw Cargo commands are acceptable when `just` is unavailable.

## Coding Style & Naming Conventions

- Let rustfmt determine source formatting and import layout.
- Use `snake_case` for modules, files, functions, and local variables; `PascalCase` for types and traits; and `SCREAMING_SNAKE_CASE` for constants.
- Put stable caller-facing types and behavior behind `src/lib.rs`; keep executable, output, and TUI concerns private to the binary crate.
- Use async cancellation through future dropping and Tokio primitives, preserve error sources with `thiserror`, and avoid printing or logging from library code.
- Prefer small, focused functions and the standard library. Add dependencies only when their production value justifies the maintenance cost.

## Testing Guidelines

- Add or update unit tests in the closest matching module. Use `tests/` when the public library, CLI process, or package boundary is what the test needs to exercise.
- Prefer deterministic table-driven tests, loopback HTTP servers, `tests/fixtures/`, and the existing test server support. Do not depend on public websites.
- `tests/fixtures/` covers CLI, configuration, report, progress, HTTP request, HTML parsing, and TUI behavior. Tests may update fixtures deliberately as the product changes, but unintentional output or ordering drift must fail.
- The end-to-end audit test normalizes only `audited_at` values, the test server's dynamically allocated origin (including its port), and spinner frames or elapsed timing when a terminal renderer includes them. The non-terminal progress fixture has no spinner or timing data, so only the dynamic origin is replaced; request count and order are never normalized.
- Library integration tests and CLI end-to-end tests share these fixtures. Ratatui screens use semantic interaction tests plus fixed-size Insta snapshots; ANSI styling and widget padding are not part of the byte-level fixture.
- Keep tests isolated from process-wide state, shared working directories, and mutable fixtures so the Rust test harness can run them concurrently.
- CI enforces rustfmt, Clippy, docs, the declared MSRV, native Linux/macOS/Windows tests, `cargo audit`, cargo-dist planning, crate packaging, and Rust coverage uploaded to Codecov.

## Commit & Pull Request Guidelines

- Match the repository’s Conventional Commit style: `feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`.
- Keep commits scoped and imperative, e.g. `fix: preserve machine-readable JSON output`.
- PRs should summarize user-visible changes, link related issues, list verification commands, and include sample CLI output when flags or reports change.

## Releases

Only publish when explicitly requested. Use Bash, jq, git-cliff, and the authenticated GitHub CLI with a full checkout.

1. On clean `main`, run `just release-prepare X.Y.Z` or `just release-prepare X.Y.Z-beta.N`. The recipe updates both Cargo files and prepends release notes. Betas cover changes since the previous tag. Stable releases include changes since the previous stable tag and remove only the matching `vX.Y.Z-beta.N` sections from `CHANGELOG.md`.
2. Review the draft for user impact, migration steps, and breaking changes. Keep the exact `## vX.Y.Z` or `## vX.Y.Z-beta.N` heading for cargo-dist. Commit the three files together as `chore(release): vX.Y.Z` (include the beta suffix when applicable) and push to `main`.
3. After the main push CI run succeeds, run `just release X.Y.Z` or `just release X.Y.Z-beta.N`. It verifies the clean checkout, remote revision, unused tag, package versions, release notes, and CI before pushing only that tag. The cargo-dist workflow repeats the version, notes, and CI checks before creating the GitHub Release and publishing to npm, Homebrew, and crates.io.

## Configuration & Security Tips

- Validate config discovery with `scoutly.config.*`, `scoutly.*`, and `.scoutly.*` JSON, YAML, or TOML fixtures in an isolated temporary directory.
- Keep HTTP behavior deterministic and bounded: preserve request cancellation, response-size limits, redirect limits, robots.txt handling, and configured concurrency/rate limits.
- Do not commit secrets or real crawl credentials; use local fixtures and loopback test servers for repeatable regression tests.
- Keep npm package generation managed by cargo-dist and publishing in `.github/workflows/publish-npm.yml`. Use npm Trusted Publishing with provenance and never add a long-lived npm token. Because npm validates the calling workflow for reusable workflows, configure the npm trusted publisher for `release.yml`, not `publish-npm.yml`, and preserve `id-token: write` on both workflows.
- Use Semantic Versioning release tags: `vX.Y.Z` for stable releases and `vX.Y.Z-beta.N` for prereleases. Prereleases publish to the npm `beta` dist-tag and the Homebrew `scoutly@beta` Cask without replacing stable channels.
