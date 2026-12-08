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

## Future work

The current implementation compares submitted declarations. Object-file extraction, binary layout checking and compiler integration are future work.

## Input limits

File inputs must be regular files and are limited to 1 MiB per file.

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
