# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- **Breaking change.** Reject empty, padded or non-printable upload credentials
  and non-ASCII input. Use the server-issued token exactly. Remove surrounding
  whitespace when reading configuration so the transmitted value matches the
  value used for error redaction.
- **Breaking change.** Bound matrix expansion before allocating the batch.
  Split checks above 1,024 requests and remove duplicate attribute keys,
  empty alternatives and malformed group lists. The Rust `expand_matrix`
  helper now returns a `Result`. See [migration steps](MIGRATION.md).

### Fixed

- Compute matrix dimensions once and build each row directly. Preserve
  escaped delimiters and qualified names in query IDs. Treat IDs as opaque.
  Read `check --json` as JSON without stripping a preview. Rejected matrix
  inputs no longer replace valid REPL defaults. With JSON output, timing
  diagnostics now go to stderr.

## [0.3.2] - 2026-12-16

### Security

- Use a random UUID alone for correlation IDs. Stop saving upload commands and
  token arguments in REPL history. Rotate previously used upload tokens and
  review stored history and correlation logs. Treat correlation IDs as opaque.
  No command syntax changes.

## [0.3.1] - 2026-12-16

### Changed

- Use Rust SDK 0.2.2 and test the CLI against the REST 0.4.0 release image.
- Refresh Serde, serde_json, Tokio, Gungraun, rstest and the lockfile. Pin
  the Rust 1.100.1 Alpine 3.25 builder, Rust toolchain and release actions.

## [0.3.0] - 2026-11-25

### Breaking changes

- Source builds require Rust 1.95.0 for Rustyline 19. Upgrade the toolchain
  before building the CLI. Prebuilt binaries have no Rust toolchain requirement.

### Changed

- Use the published Rust SDK 0.2.1 and test CLI commands against REST 0.3.0.
- Update the interactive editor to Rustyline 19 and refresh HTTP transport dependencies.

## [0.2.0] - 2026-10-03

### Breaking changes

- Require Rust 1.93.1 or newer for source builds, matching Rust SDK 0.2.0.
  Upgrade the toolchain before building the CLI.

### Changed

- Preserve function symbols in benchmark builds so Callgrind measures the matrix
  functions instead of reporting zero instructions.

- Refresh UUID, Gungraun 0.20, the complete lockfile, and reviewed immutable
  Action pins ahead of the next release.

- Update Rust dependencies, including dirs 7 and rstest 0.27, and refresh the
  complete lockfile. Require the published Rust SDK 0.2.0 exactly and verify
  commands against the immutable REST 0.2.0 image with Core/Bundle 0.3.0.
- Refresh immutable GitHub Actions pins and use the Rust 1.98.1 Alpine builder
  image pinned by digest.

## [0.1.0] - 2026-09-06

### Breaking changes

- Adopt the strict Rust SDK and REST 0.1.0 contract. Required metadata is validated
  before display, including schema configuration, batch limits, and complete state
  versions. Remove legacy unlimited-batch and omitted-schema fallbacks.
- Replace the historical compatibility matrix with immutable release integration.
  Use declared label targets and format 2 bundles; see [MIGRATION.md](MIGRATION.md).
- Require the published Rust SDK 0.1.0 package and pin the released REST 0.1.0
  image for integration; remove temporary candidate Git dependencies.

### Security

- Update locked h2 to 0.4.19 and chacha20 to 0.10.2. Use tabled 0.22 to remove
  the unmaintained proc-macro-error2 dependency and its future compatibility warning.

### Changed

- Correct the advertised minimum Rust version to 1.89, matching the file-lock APIs
  already used by Rustyline 18. CI verifies that minimum explicitly.
- Preserve label configuration and generation metadata in JSON output. Human
  authorization output shows the engine generation and available label identifier
  alongside the policy hash. Generation is local to one engine instance.

## [0.0.2] - 2026-08-15

### Changed

- Move the canonical source repository and release downloads to the `treetop-policy-engine`
  organization, and use organization-owned server images in compatibility checks.
- Update to `treetop-client` 0.0.3, verify the CLI command surface against treetop-rest v0.0.10
  through v0.0.12, and extend the documented stable client contract through v0.0.12.
- Refresh Rust dependencies to the latest releases compatible with Rust 1.88 and pin GitHub
  Actions to their latest stable revisions.

## [0.0.1] - 2026-08-13

### Added

- Extract the CLI and REPL shipped by treetop-rest v0.0.10 into a fresh-history MIT repository.
- Preserve commands, output modes, exit behavior, matrix syntax, REPL state, configuration keys,
  environment variables, and platform-standard history/config paths.
- Use exactly `treetop-client = "=0.0.2"` for typed requests, validated responses, URL handling,
  bounded response bodies, redirect protection, and token-redacted errors.
- Add `--server-url`, `TREETOP_CLI_SERVER_URL`, and `server_url` configuration with documented
  precedence while retaining legacy host and port settings.
- Create upload-capable clients only within upload commands through `UploadToken` and `CanUpload`.
- Add stable/beta/nightly CI, Markdown lint, rolling `main-latest` binaries, and signed immutable
  release artifacts for static Linux x86_64/ARM64, Apple Silicon macOS, and Windows x86_64.

[Unreleased]: https://github.com/treetop-policy-engine/treetop-cli/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/treetop-policy-engine/treetop-cli/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/treetop-policy-engine/treetop-cli/compare/v0.2.0...v0.3.0
[0.1.0]: https://github.com/treetop-policy-engine/treetop-cli/compare/v0.0.2...v0.1.0
[0.0.2]: https://github.com/treetop-policy-engine/treetop-cli/releases/tag/v0.0.2
[0.0.1]: https://github.com/treetop-policy-engine/treetop-cli/releases/tag/v0.0.1

[0.2.0]: https://github.com/treetop-policy-engine/treetop-cli/compare/v0.1.0...v0.2.0
