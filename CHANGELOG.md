# Changelog

All notable changes to this project will be documented in this file.

## v0.7.0

[Compare v0.6.0...v0.7.0](https://github.com/nelsonlaidev/scoutly/compare/v0.6.0...v0.7.0) - 2026-12-26

### Added

- Use `--fail-on error` or `--fail-on warning` in CI. Scoutly writes the report before exiting with status 3 when findings meet the threshold. Add `--baseline previous.json` to flag new findings against a previous report for the same starting URL.
- Export a standalone HTML report with `--format html` to share findings offline.
- Enable five optional rules for missing, invalid, or conflicting canonical links, noindex directives, and duplicate titles. All five are off by default.
- Run an audit in GitHub Actions with the Scoutly composite action.

### Changed

- Concurrent checks report progress as they finish. The final report keeps discovery order.

### Breaking changes for Rust callers

- Update exhaustive matches on `Rule` and `IssueCode` to handle `MissingCanonical`, `InvalidCanonical`, `ConflictingCanonical`, `Noindex`, and `DuplicateTitle`. `Rule::ALL` now contains 30 entries.

### Fixed

- _(release)_ Validate Homebrew casks by fully qualified name - ([02c7919](https://github.com/nelsonlaidev/scoutly/commit/02c7919d4be6f40c0b5120d8e76f4fee036759c9))

## v0.6.0

[Compare v0.5.0...v0.6.0](https://github.com/nelsonlaidev/scoutly/compare/v0.5.0...v0.6.0) - 2026-12-14

### Added

- Accept URLs without protocols - ([7f1912b](https://github.com/nelsonlaidev/scoutly/commit/7f1912b04777173c6f00f870a39f3dee6148cc9e))
- Add ctrl and alt editing shortcuts to tui inputs - ([7c3fb92](https://github.com/nelsonlaidev/scoutly/commit/7c3fb92d6e5b595b56bfe155bc1c668b242c06df))

### Fixed

- Use application palette for TUI buttons - ([e71cb08](https://github.com/nelsonlaidev/scoutly/commit/e71cb0858e7701b3e8fbb463a27f402ce2424d33))
- Install nasm for windows i686 release - ([7814d0b](https://github.com/nelsonlaidev/scoutly/commit/7814d0bed7aa2f12c1007a40a3bd170206b23597))
- Use ring for rustls crypto - ([240c76c](https://github.com/nelsonlaidev/scoutly/commit/240c76c70b654c62226fbea940fa810cc458fe30))
- Drop windows arm64 release target - ([4b3b397](https://github.com/nelsonlaidev/scoutly/commit/4b3b3977c6fbcf0995431243594bf4c06dc0a16d))
- Repair prerelease publishing - ([cc0e8a0](https://github.com/nelsonlaidev/scoutly/commit/cc0e8a0a8f9eaefc38a51602020872b04f8379ee))
- Align boolean mouse clicks with rendered labels - ([8c91cda](https://github.com/nelsonlaidev/scoutly/commit/8c91cda3bedbdfcf847b285f047f5e1404b73ecb))

### Changed

- Migrate Scoutly to Rust (#8) - ([10aed23](https://github.com/nelsonlaidev/scoutly/commit/10aed23a39b94a71a4b260b2cab55f38a0050f6b))

### Dependencies

- _(deps)_ Update locked dependencies to resolve RustSec advisories - ([43bfec3](https://github.com/nelsonlaidev/scoutly/commit/43bfec376527331a106c4f7195105f519a76926e))

## v0.5.0

[Compare v0.5.0-beta.1...v0.5.0](https://github.com/nelsonlaidev/scoutly/compare/v0.5.0-beta.1...v0.5.0) - 2026-09-08

### Features

- Add configurable audit rules - ([65d17c0](https://github.com/nelsonlaidev/scoutly/commit/65d17c082459febe6a127f5929c9a11ee0cec56c))

### Documentation

- Fix stable Homebrew install command - ([d1f070c](https://github.com/nelsonlaidev/scoutly/commit/d1f070c6bc4c0fdf644d99a41885cbd3557123fb))
- Simplify release process into AGENTS.md - ([77d2389](https://github.com/nelsonlaidev/scoutly/commit/77d23890c0d4d3fda45c74bfe2f5a0e752d927a1))

## v0.5.0-beta.1

[Compare v0.4.0...v0.5.0-beta.1](https://github.com/nelsonlaidev/scoutly/compare/v0.4.0...v0.5.0-beta.1) - 2026-09-06

### Features

- Add sitemap visibility to crawl reports and TUI - ([fa4e762](https://github.com/nelsonlaidev/scoutly/commit/fa4e76214836983bd9e86418e95ea9de549c01ec))
- Publish releases to Homebrew - ([2d2667c](https://github.com/nelsonlaidev/scoutly/commit/2d2667c640787980f7397e3bb690bff9579aa923))
- Add npm and prerelease distribution - ([1da6178](https://github.com/nelsonlaidev/scoutly/commit/1da6178c2e0e13ed469c4a38bda328fe886ea357))

### Bug Fixes

- Resolve critical panics, thread safety, UTF-8 correctness, and code quality issues - ([072dbaa](https://github.com/nelsonlaidev/scoutly/commit/072dbaab1d90f37feae4037e3a0f4c5d9bd643ed))
- Restore cross-platform CI - ([b30058f](https://github.com/nelsonlaidev/scoutly/commit/b30058f026425307cae292f187385e6dfd4f5d5d))
- Upgrade Go to 1.26.6 - ([a9e8247](https://github.com/nelsonlaidev/scoutly/commit/a9e82472a207213d856f760d4112172fd8c39ba8))

### Chores

- Update deps - ([a624a62](https://github.com/nelsonlaidev/scoutly/commit/a624a62dc8c8dfd57d857b2cdbf4a5a8319f5afe))
- Format and update some files - ([c5b553f](https://github.com/nelsonlaidev/scoutly/commit/c5b553fc87074c3e1cd5c3c7bc49158340bc2f6f))
- Restore Go Codecov configuration - ([2b25753](https://github.com/nelsonlaidev/scoutly/commit/2b25753566fc792cf41b61732199da11f84e1b2f))

### Documentation

- Add prebuilt binary install options and remove internal release process - ([6622853](https://github.com/nelsonlaidev/scoutly/commit/6622853ee0227363de3a2feca8f67e8c0be5178c))
- Sync README with actual CLI help, add Open Graph checks and update checker features - ([746bbb7](https://github.com/nelsonlaidev/scoutly/commit/746bbb7d1de698908ac0a839f35fde948b47223c))

### Refactor

- Move reporter unit tests to src/reporter.rs - ([143b5b0](https://github.com/nelsonlaidev/scoutly/commit/143b5b0eec97f0d973b73819f1b40483e65a5e6b))
- Migrate Scoutly from Rust to Go - ([b17942c](https://github.com/nelsonlaidev/scoutly/commit/b17942c374b6fba8b75eafdebdb2040a753adcbf))

### Testing

- Add comprehensive test coverage and extract testable helpers - ([6106d28](https://github.com/nelsonlaidev/scoutly/commit/6106d28c7f23b337c9fa90732f0ea4431dd1d606))

## v0.4.0

[Compare v0.3.0...v0.4.0](https://github.com/nelsonlaidev/scoutly/compare/v0.3.0...v0.4.0) - 2026-04-05

### Features

- Surface newer Scoutly releases before scans start - ([c982c95](https://github.com/nelsonlaidev/scoutly/commit/c982c9500b1531c96dbb7fdcbac641ec2779201d))
- Enable env-driven debug logging for update checks - ([cd2c54c](https://github.com/nelsonlaidev/scoutly/commit/cd2c54c811d4028a3da969f9c6e25d838f6377db))
- Make the TUI's primary panes feel focused - ([bca160e](https://github.com/nelsonlaidev/scoutly/commit/bca160e2ddd6690e868fab77b916785fe6f0a8d7))
- Polish the crawl progress panel for live scans - ([0643eba](https://github.com/nelsonlaidev/scoutly/commit/0643eba3ae1820f1bfad3b445633dfce039b6637))
- Add aarch64-pc-windows-msvc target to build configurations - ([c558a17](https://github.com/nelsonlaidev/scoutly/commit/c558a17e9773424c90a8c37a096719d806f3d4c8))
- Make crawl results easier to inspect across page and link slices - ([d092c46](https://github.com/nelsonlaidev/scoutly/commit/d092c46e4d72b565080a1c720335d7851723d23e))

### Bug Fixes

- Prevent media assets from polluting crawl results - ([e1630f5](https://github.com/nelsonlaidev/scoutly/commit/e1630f51cf30e34815de2cafcd04dca528a8b813))
- Prevent special-scheme links from breaking scans - ([f249acd](https://github.com/nelsonlaidev/scoutly/commit/f249acdc23e7d2845b54e1b8713b3de99cca9e1b))
- Remove black background from URL input field - ([cefb487](https://github.com/nelsonlaidev/scoutly/commit/cefb487edeeeb8724653712df6c8313967556ca5))

### Chores

- Update cliff config - ([a1b7a86](https://github.com/nelsonlaidev/scoutly/commit/a1b7a86e204c346587f0568f273ea0dd5890b131))
- Update cargo-dist-version to 0.31.0 - ([ca82ec9](https://github.com/nelsonlaidev/scoutly/commit/ca82ec9f28909a1d7236b53243cd269d43e95c82))
- _(release)_ Prepare v0.4.0 - ([1d3a463](https://github.com/nelsonlaidev/scoutly/commit/1d3a463e2a32133792fab8e161d9f396aec7088e))

### Continuous Integration

- Fix release workflow - ([8ecf44b](https://github.com/nelsonlaidev/scoutly/commit/8ecf44b5a29381bbb2a05dc845cd42f67f308f4b))

### Documentation

- Add flowchart to illustrate the crawling and analysis process - ([c235d27](https://github.com/nelsonlaidev/scoutly/commit/c235d27dd4cb3e6b1b8531e4548aa634624c2d43))
- Update release guide - ([9afa460](https://github.com/nelsonlaidev/scoutly/commit/9afa4604a116a42c2c8fc310969089a73d0e8b63))
- Update release guide - ([29c3152](https://github.com/nelsonlaidev/scoutly/commit/29c3152c0d6131855658e51d650eba6baf3e7db8))
- Update release guide - ([78a945c](https://github.com/nelsonlaidev/scoutly/commit/78a945cb9831d9ecd025e3ec80e37598436c97cb))

### Refactor

- Remove the word of "classic" - ([054bba5](https://github.com/nelsonlaidev/scoutly/commit/054bba5834139f67778c54e686620a5c468029e3))

### Styling

- Format - ([a09eaf8](https://github.com/nelsonlaidev/scoutly/commit/a09eaf8d0d4981c4b9cb1c3c9afba6278b387638))

### Testing

- Improve integration test parallelism and reliability - ([4438454](https://github.com/nelsonlaidev/scoutly/commit/443845478b443758abaa9bfc16f030c609e18bbf))
- Improve launch mode resolution test coverage - ([8421cfb](https://github.com/nelsonlaidev/scoutly/commit/8421cfbbe4654adc9a5c5b4f4a49998a80b7b029))
- Keep integration tests stable under low file-descriptor limits - ([756bc76](https://github.com/nelsonlaidev/scoutly/commit/756bc76e8cc8d152800713037ab80a0cc685faaf))

## v0.3.0

[Compare v0.2.0...v0.3.0](https://github.com/nelsonlaidev/scoutly/compare/v0.2.0...v0.3.0) - 2026-04-02

### Features

- Reduce friction for interactive Scoutly scans - ([0b3d42a](https://github.com/nelsonlaidev/scoutly/commit/0b3d42a500ca401fd5ecf21604a7440fd4e4e355))

### Bug Fixes

- Update comment in .gitignore for clarity - ([49cc975](https://github.com/nelsonlaidev/scoutly/commit/49cc97515735d720144fe7a15adf3ea3ff948508))
- Surface the most severe issues first in the TUI details panel - ([3e024da](https://github.com/nelsonlaidev/scoutly/commit/3e024dac7668d49067c02b01d395ddec4e26512c))
- Prevent silent waits during crawl feedback - ([54abb49](https://github.com/nelsonlaidev/scoutly/commit/54abb496fe335260a3c9ff0301d5acaa06dad829))
- Regenerate cargo-dist release workflow - ([13de210](https://github.com/nelsonlaidev/scoutly/commit/13de21010d15f9e993f85af949d0434c31523c41))

### Chores

- Add AGENTS.md - ([a9cabab](https://github.com/nelsonlaidev/scoutly/commit/a9cabab5065fb76b62de70446e65ae9658877551))

### Documentation

- Update readme - ([d648400](https://github.com/nelsonlaidev/scoutly/commit/d648400113eaae4e8b456166c7279f438a1fed45))

### Refactor

- Harden Scoutly runtime config and crawl result handling - ([194720e](https://github.com/nelsonlaidev/scoutly/commit/194720ee1ced174ae5cb6119caab8c5bdf172d8d))

## v0.2.0

[Compare v0.1.1...v0.2.0](https://github.com/nelsonlaidev/scoutly/compare/v0.1.1...v0.2.0) - 2025-11-20

### Features

- Add URL scheme validation - ([53d9bf8](https://github.com/nelsonlaidev/scoutly/commit/53d9bf888848170290b897b229075e2ac287ffee))
- Add content-type validation - ([9faf08a](https://github.com/nelsonlaidev/scoutly/commit/9faf08ae880f29ed049fb0be6c1eee6f3db8e5a2))
- Replace eprintln! with structured logging - ([4e15269](https://github.com/nelsonlaidev/scoutly/commit/4e15269133b3e162c501928373a035347b5d98a7))
- Add rate limiting configuration structure - ([6659a69](https://github.com/nelsonlaidev/scoutly/commit/6659a69c357e405b012279aefb3c3e32ad1afe6d))
- Implement rate limiting with governor - ([0cbff74](https://github.com/nelsonlaidev/scoutly/commit/0cbff747c891d4134b2d8269fc712d9595c0bf0f))
- Concurrent crawling - ([39209ab](https://github.com/nelsonlaidev/scoutly/commit/39209abb19c7a5458c7caf7fee692a076217d0ee))
- Expose more CLI options - ([600d10a](https://github.com/nelsonlaidev/scoutly/commit/600d10a1728d2e1eaef89c697ec0e92208c69d5c))
- Add robots.txt support to web crawler (#3) - ([e334454](https://github.com/nelsonlaidev/scoutly/commit/e334454799e190b47677056349f64608ded4b315))
- Add progress bar (#4) - ([ccf810d](https://github.com/nelsonlaidev/scoutly/commit/ccf810d3f7a02ee0a68a7c79c28c8ca70bfac24d))
- Build cross-platform config file parser (#5) - ([72a30f6](https://github.com/nelsonlaidev/scoutly/commit/72a30f6fc049df338457864fc7c128ed7b88d031))
- Add open graph meta tag validation (#6) - ([06721b5](https://github.com/nelsonlaidev/scoutly/commit/06721b5acb92950fdca4d04015f5c73ce93a2038))

### Bug Fixes

- No pontential panic in selector parsing - ([624ad3c](https://github.com/nelsonlaidev/scoutly/commit/624ad3c975ae9a2454532a468bd2bf6568d2e664))
- Max_pages off-by-one issue - ([01d72a7](https://github.com/nelsonlaidev/scoutly/commit/01d72a76db1a5e07321f401f3d17ce1bd0a060f9))

### Chores

- New deps - ([13cdb8e](https://github.com/nelsonlaidev/scoutly/commit/13cdb8e3974e30f2aa941a05be70c71878bd0ba8))
- Try to build for aarch64-pc-windows-msvc - ([171e51d](https://github.com/nelsonlaidev/scoutly/commit/171e51d99afed8306d17a4358ed9a2b19ffb24de))
- Update cliff config - ([fd44a79](https://github.com/nelsonlaidev/scoutly/commit/fd44a79e8c7863adb8e40dbae095e792ac8b1f60))
- Update cliff config - ([672921a](https://github.com/nelsonlaidev/scoutly/commit/672921a3dd50cc3815f590328a7093979fa053c2))
- Don't build for aarch64-pc-windows-msvc - ([c2a4d51](https://github.com/nelsonlaidev/scoutly/commit/c2a4d51018964a54292abfdb985cea04d499d9b9))

### Performance

- Optimize URL parsing by parsing once and reusing - ([59a1f5f](https://github.com/nelsonlaidev/scoutly/commit/59a1f5fcbd4f50321adb631841182f8fa94c841f))

### Refactor

- Link extraction to single DOM pass - ([a3cc9a3](https://github.com/nelsonlaidev/scoutly/commit/a3cc9a3c6e98bbd6e9643c7e8b47879d69fa6e91))
- Use let-chains and idiomatic empty checks - ([04259b0](https://github.com/nelsonlaidev/scoutly/commit/04259b0b722816a2aaeda5d093c2ac3b6e40d780))

### Testing

- Add tests for content-type validation, rate limiting, concurrency - ([acef227](https://github.com/nelsonlaidev/scoutly/commit/acef227a50cb60e5feb2a220c6110d07c9d84b67))
- Increase test coverage (#7) - ([6cc3594](https://github.com/nelsonlaidev/scoutly/commit/6cc3594bbfb3320415261112e83f3c47728859eb))

## v0.1.1

[Compare v0.1.0...v0.1.1](https://github.com/nelsonlaidev/scoutly/compare/v0.1.0...v0.1.1) - 2025-11-09

### Bug Fixes

- Should compare port when checking external url - ([7533344](https://github.com/nelsonlaidev/scoutly/commit/75333448888fb944e5307cf4660841db43073af2))

### Testing

- Add basic cli test - ([19efafc](https://github.com/nelsonlaidev/scoutly/commit/19efafcec5efa2147708c97e90598579bac1e145))
- Add tests for max_depth, follow_external params - ([ba9b4ef](https://github.com/nelsonlaidev/scoutly/commit/ba9b4ef7a6f4fc5f06d4779f5d5b4de16ab062a5))
- Platform-specific pattern in cli_test - ([a02985e](https://github.com/nelsonlaidev/scoutly/commit/a02985e0daf9e5d3e7e098c9a33db8a2cf18539d))

## v0.1.0

[View v0.1.0](https://github.com/nelsonlaidev/scoutly/tree/v0.1.0) - 2025-11-06

### Bug Fixes

- Don't analyze SEO for non-html pages - ([ec93116](https://github.com/nelsonlaidev/scoutly/commit/ec9311641c92079ea9638eb4ebac2ea548b2863d))

### Chores

- Initial commit - ([5122efb](https://github.com/nelsonlaidev/scoutly/commit/5122efb3d317a75cabdda955f48dd0344db11654))
- Add lefthook - ([f8785ff](https://github.com/nelsonlaidev/scoutly/commit/f8785ff8b8a212e65226c613f68671b54d15fce1))
- Update lefthook config - ([c95b68f](https://github.com/nelsonlaidev/scoutly/commit/c95b68f2d8e49fcbe9ae304fffdc7b42c42d4879))
- Specify rust version - ([0715f69](https://github.com/nelsonlaidev/scoutly/commit/0715f69ec3548a75a06523b4c518612e742f7a92))
- Add CODEOWNERS and FUNDING.yml - ([7f431af](https://github.com/nelsonlaidev/scoutly/commit/7f431af1952cf4fdf302fb99babfedf2b6023903))
- Update Cargo.toml - ([ee8f5f0](https://github.com/nelsonlaidev/scoutly/commit/ee8f5f08e86e08bfb114145903b5d9a78f470f80))
- Update codecov config - ([b8d9a95](https://github.com/nelsonlaidev/scoutly/commit/b8d9a95a8559f984741647bc4f8fdcd720286824))
- Add release workflow - ([2f51608](https://github.com/nelsonlaidev/scoutly/commit/2f516087a0d045eceab641aff0207771863688cf))
- Update cargo-dist config - ([3b397e2](https://github.com/nelsonlaidev/scoutly/commit/3b397e26d5029e689c7250455540058fe92004e6))
- Alpha 1 - ([a5b7da1](https://github.com/nelsonlaidev/scoutly/commit/a5b7da1ad5783b3b0b5b04c4c98199c082e8b410))
- Add cliff config - ([993b060](https://github.com/nelsonlaidev/scoutly/commit/993b060f5e1073c96f3f55380342b9eaa00ded20))
- Add rust-toolchain - ([19ea00b](https://github.com/nelsonlaidev/scoutly/commit/19ea00b2f5358b83cdc4e349d3cf0643462c1982))
- Update rust-toolchain config - ([68d8317](https://github.com/nelsonlaidev/scoutly/commit/68d8317e41e35f6c76667e9b66c7c5496af82125))
- Update reqwest dependencies to include rustls-tls feature - ([fde1e79](https://github.com/nelsonlaidev/scoutly/commit/fde1e7900206f0282ece915fa0c2c09f9dad313b))
- Temporarily skip aarch64-pc-windows-msvc builds - ([ea00889](https://github.com/nelsonlaidev/scoutly/commit/ea008894e16946b421a33a68ec31f8c2ccca3ad3))
- Version 0.1.0 - ([6a035ca](https://github.com/nelsonlaidev/scoutly/commit/6a035ca4fbd5cbdf010c8760401c87a7d660a11a))
- Add npm package name to dist-workspace - ([36ddb41](https://github.com/nelsonlaidev/scoutly/commit/36ddb41f304314e1416e566e4c691bf89cac0fc6))
- Publish to npm - ([570f726](https://github.com/nelsonlaidev/scoutly/commit/570f726de3db590e1dd7a1b03b84b08efc6c09e1))
- _(release)_ Prepare for v0.1.0 - ([638755a](https://github.com/nelsonlaidev/scoutly/commit/638755adfdf0b5ed851b1ab7faea94211e355171))

### Continuous Integration

- Add quality checks - ([f28fddf](https://github.com/nelsonlaidev/scoutly/commit/f28fddf4d1447fb53342609f5fc4b11e1c8b1234))
- Cross platform ci, check formatting - ([e17ced6](https://github.com/nelsonlaidev/scoutly/commit/e17ced626b238d14d54c7b17b79dff4b28f254f1))
- Update ci - ([073adc4](https://github.com/nelsonlaidev/scoutly/commit/073adc42848bd7e330cd2aaa05c96b96c77a8f18))
- Add codecov - ([1f44eab](https://github.com/nelsonlaidev/scoutly/commit/1f44eab573c9903f710203cd49d26853c6f78fac))
- Make the code consistent - ([8d7ed2c](https://github.com/nelsonlaidev/scoutly/commit/8d7ed2c8ab20afac664ae9f904fa2053c1e6da84))
- Specify permissions - ([e07b75e](https://github.com/nelsonlaidev/scoutly/commit/e07b75eed523d063404cf4551e6b95f64301c306))
- Update ci - ([0f66dfc](https://github.com/nelsonlaidev/scoutly/commit/0f66dfc8180dacb2a89c87fc4364b309322f5e3c))

### Documentation

- Update readme - ([cd352fd](https://github.com/nelsonlaidev/scoutly/commit/cd352fdbf13db1fccc661699e2a264e1f1e11d34))
- Update readme - ([fe0820e](https://github.com/nelsonlaidev/scoutly/commit/fe0820e7ef5035b89e7a5387db61b84e1414347c))

### Refactor

- Format code - ([409d55d](https://github.com/nelsonlaidev/scoutly/commit/409d55d5628a7dce7b9a34f73f940ecdda5d87e6))
- Fix clippy warnings - ([dfa413c](https://github.com/nelsonlaidev/scoutly/commit/dfa413c0fb04264fff5a7d1317b70f294ef06f97))
- Format code - ([a088bab](https://github.com/nelsonlaidev/scoutly/commit/a088bab578d02175e718d033935d73a0dc9193f3))

### Testing

- Coverage (#1) - ([979e6eb](https://github.com/nelsonlaidev/scoutly/commit/979e6eb0dba070dd7a7b85f73d38a92f0873bf88))
- More coverage (#2) - ([3290f46](https://github.com/nelsonlaidev/scoutly/commit/3290f465ffc706eada1c44a34b073a11daf6960b))


