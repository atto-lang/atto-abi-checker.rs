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
