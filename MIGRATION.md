# Migration guide

## Unreleased matrix validation

Split matrices into checks of at most 1,024 requests. This local limit uses
the SDK default even if a server permits larger batches. Check the server's
reported limit if a smaller batch is rejected.

Quote shell values such as `'alice|bob'`. Remove empty alternatives, nested
brackets and dangling escapes. Use one trailing group list per principal
and omit it for users without groups. Brackets are reserved in principals
and cannot be escaped. Combine repeated resource keys into one
argument such as `--resource-attribute 'level=low|high'`. See
[the matrix guide](docs/matrix.md) for literal delimiters.

Read `check --json` directly without removing a preview line. Collect
`--timing` from stderr in JSON mode. Match the exact
returned correlation ID instead of reconstructing it from shortened names.
IDs retain namespaces and escape literal pipes and backslashes. Rust code
calling the CLI library's `expand_matrix` must now handle its `Result`.

## Unreleased upload validation

Supply the exact server-issued token to `--token`. Remove surrounding
whitespace or file terminators from configuration before invoking the CLI.
Only nonempty printable ASCII is accepted. Internal spaces are allowed.
Malformed credentials fail locally before reading the upload file.

## CLI 0.3.2 credential protection

Upgrade the CLI and rotate upload tokens used by earlier versions. Earlier correlation
headers could include command arguments. Review access to retained request logs and
remove sensitive entries from the history file shown by `show` with the REPL closed.
Existing history files are not automatically rewritten. Treat correlation IDs as opaque
UUIDs and remove any log processing that parses commands from them.

## CLI 0.3.1 with REST 0.4.0

Install the native 0.3.1 archive for your platform or build with Rust 1.95.0
or newer and Rust SDK 0.2.2. Configuration and commands are unchanged.
Rebuild and re-sign policy archives with Bundle CLI 0.5.0 before upgrading REST.

## CLI 0.3.0 with REST 0.3.0

The CLI uses Rust SDK 0.2.1 with REST 0.3.0. Before updating the server,
rebuild and re-sign archives with Bundle CLI 0.4.0.

Upgrade Rust to 1.95.0 or later before building the CLI from source.
Rustyline 19 uses the `cfg_select!` macro stabilized in Rust 1.95.

## CLI 0.2.0 with REST 0.2.0

Install the CLI 0.2.0 native archive for your platform. Source builds require
Rust 1.93.1 or newer and the exact published Rust SDK 0.2.0 dependency. CLI
flags, output modes, configuration, history, and the strict HTTP JSON contract
are unchanged. CI tests every command against the immutable REST 0.2.0 image
with Core and Bundle 0.3.0.

Before upgrading the server, rebuild and re-sign policy archives with Bundle
CLI 0.3.0 (or Bundle Action v3). REST 0.2.0 rejects older generator versions,
including existing archives whose source manifests use format 2.

## Breaking 0.1.0 migration

Upgrade CLI, the Rust SDK, and REST to the coordinated 0.1.0 contract. Early
releases prioritize correctness and one strict contract over compatibility.

The CLI uses the official SDK for every HTTP operation. Status now requires
schema metadata, request limits, and context capabilities. Batch size is always
reported. Incomplete old-server responses fail parsing instead of displaying
inferred defaults. Authorization versions include required `hash`, `loaded_at`,
`label_set` (nullable), and unsigned `generation`. Policy listings remain
non-authoritative candidates; use `check` to request an authorization decision.

## Declared labels and format 2

Bundle and REST configurations now use:

```json
{
  "target": {"resource_type": "App::Host", "attribute": "labels"},
  "field": "name",
  "patterns": [{"name": "prod", "regex": "^prod"}]
}
```

Replace `kind`/`output`, set module and bundle manifests to format 2, rebuild
archives, and re-sign them. Each exact resource-type/attribute tuple has one
owner. Different resource types can own the same attribute name. Sanitization
also follows scope, so constrain resource types before trusting derived labels.

Use `/livez`, `/readyz`, and `/openapi.json` in scripts that previously used the
removed health or OpenAPI aliases. CLI command names and matrix syntax still
use the documented command surface; the SDK provides the strict wire contract.

### Published dependencies and release order

CLI requires the exact Rust SDK 0.2.0 package from crates.io. Its lockfile uses the
registry release without candidate Git patches. CI exercises all commands against
the immutable REST 0.2.0 release image. Release Core, Bundle, REST, and the Rust SDK
in that order before releasing CLI 0.2.0.
