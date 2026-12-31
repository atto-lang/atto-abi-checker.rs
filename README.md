# Check exported ABI declarations

Compare two symbol manifests and report removed symbols or changes to their calling convention, parameter types, or return type. New symbols are allowed.

## Input

Each non-comment line contains four whitespace-separated fields: symbol, calling convention, comma-separated parameter types (or `-`), and result type. Field values are compared literally. Duplicate symbols are errors.

## Run

```sh
cargo run --locked -- examples/baseline.txt examples/candidate.txt
```

Expected stdout:

```text
changed counter_next: c i64 i64 -> c i64 i32
```

The example exits 1 for an incompatibility. Compatible inputs exit 0 and malformed inputs exit 2.

Run the Rust tests with `cargo test --locked`.

## Synchronous actor upgrades

```sh
cargo run --locked -- actor baseline.bin candidate.bin
```

Each input is exactly one 152-byte native-endian `atto_actor_manifest_v1` as
defined by the Atto C17 actor ABI. Use files produced on the same architecture.
A 56-byte image without the complete manifest is insufficient. This mode
assumes all ten v1 extensions are available. It checks both manifests, rejects
capability escalation and protocol changes, and identifies changes requiring
migration. To test reverse compatibility swap the inputs. A migration decision
never authorizes direct installation.

Exit 0 means the static checks passed. Exit 1 denies the upgrade (including
migration required or hotload disabled). Exit 2 indicates malformed input,
an unsupported manifest format or an I/O error. The checker does not verify
executable provenance, execute migrations or grant runtime authority.

## Future work

The current implementation compares submitted declarations. Object-file extraction, binary layout checking and compiler integration are future work.

## Input limits

File inputs must be regular files and are limited to 1 MiB per file.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang ABI compatibility verification CLI.

### Responsibilities

Validate foreign interfaces, calling conventions and data layouts.

### Command-line interface

Target launcher interface:

```bash
atto abi-check --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-abi-checker.rs |
| Language | Rust |
| Category | ffi |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, ffi |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
## AI implementation handoff (proposed, not verified)

### Architectural purpose

Own deterministic ABI compatibility diagnostics, not a separate compiler or target ABI authority.

### Module boundaries

Current inspected entry point: `src/main.rs`, with `input` module and unit tests. `Cargo.toml` defines the package. Preserve existing examples and CLI behavior. Proposed files (create only after inspecting current tree): schema.rs: versioned symbol/layout manifests; extract.rs: object adapters; compare.rs: compatibility; tests/fixtures/: baseline/candidate pairs.

### Dependencies and integration contracts

atto-spec and atto-target-profiles define ABI rules; atto-source.* emit versioned manifests; atto-platform-conformance owns actual linked-guest evidence. Pin schema versions and source revisions; reject missing or incompatible inputs rather than silently translating semantics. Backend support must be recorded per target, not inferred from a host-only test.

### Implementation phases

- [ ] Extract compare logic from CLI without altering exit codes.
- [ ] Define target-qualified manifest schema and reject unknown types/versions.
- [ ] Extract real object symbols and layout evidence, including calling convention, alignment and padding.
- [ ] Compare compiler-produced artifacts and link/run representative guests.
- [ ] Publish reproducible per-target receipts.

### Acceptance and verification

New symbols remain compatible; removed or changed symbols fail; malformed and duplicate entries fail separately. Exhaustively enumerate small symbol maps; compare independently defined compatibility oracle; test ABI mismatch and intentionally defective comparator. Real linked guest evidence is required for binary compatibility.

Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` where supported; execute documented examples and assert stdout, stderr and exit status. Record toolchain, exact head/tree SHA, commands, actual steps, results, fixture counts and negative controls. These commands are proposed gates, not an executed receipt. Distinguish bounded models, solver proofs, unit tests and actual generated guest execution.

### Agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions first. Inspect main, existing PRs, issues and relevant legacy work. Update existing candidates rather than duplicate changes; resolve conflicts semantically and requalify changed trees. Start each implementation slice with a failing regression and a scoped draft PR. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) contracts; distinguish Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime support where applicable. Zero-step CI is NOT_EXECUTED. Alternate private CI requires independently approved exact source/destination transfer, verified tree identity and no cross-org credentials. Preserve all review gates. At handoff record status, blockers and the next smallest testable slice.
