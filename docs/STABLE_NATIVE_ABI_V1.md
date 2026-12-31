# Stable native ABI v1 (proposed)

Status: proposal (roadmap item 42). This repository already compares exported
ABI declarations (symbol manifest diff: calling convention, parameter types,
result type). This document is the contract that feeds those manifests: the
rules every Atto backend must follow when it emits or consumes the native ABI,
so that `atto-abi-checker.rs` diffs are meaningful and backends interoperate.

Companion evidence:

- `atto-spec/language/callable-owned-closure-abi-v1.md` — closure ownership
  transfer across the ABI boundary.
- `atto-spec/language/aggregate-return-reservation-native-v2.md` — aggregate
  return reservation.
- `atto-spec/language/readonly-single-field-shape-abi-v0.md` — single-field
  shape ABI.
- Per-backend portable scalar ABI PRs: forge #918/#915/#248, cranelift #737,
  js #159, java #3455, and this repo's PR #4 (exhaustive literal ABI +
  AI rollout).

## 1. Scope

The native ABI governs calls between separately compiled Atto artifacts and
between Atto and host FFI. It does **not** govern actor mailbox delivery
(message ABI is a separate surface with its own envelope rules — see
`atto-deploy-stack.rs/docs/mixed-version-rolling-upgrade-v1.md`).

## 2. Calling conventions

Each convention is a named member of a closed enum; backends must not invent
ad-hoc conventions:

| Name | Used for |
| --- | --- |
| `atto-c` | C-compatible surface functions (host FFI, exported entry points) |
| `atto-portable` | Compiler-internal cross-artifact calls: fixed-width scalar registers only, no hidden pointers |
| `atto-actor` | Actor spawn/continuation entry points (message payload by reservation, Section 5) |

A symbol manifest line (this repo's existing format) records
`symbol convention params result`. The convention field is one of the three
names above; a manifest using anything else is malformed (exit 2).

## 3. Value layout rules

1. **Portable scalars.** Only `i8..i64`, `u8..u64`, `f32`, `f64`, `bool`
   (one byte) and pointer-width integers pass in portable registers. Nothing
   wider passes by value; wider values go through reservation (Section 5).
2. **Aggregates.** Structs/tuples larger than one register pass by hidden
   pointer, except the single-field shape exception in
   `readonly-single-field-shape-abi-v0.md`.
3. **Returns.** One scalar return uses the register return slot. Aggregate
   returns use the reservation protocol of
   `aggregate-return-reservation-native-v2.md`: the callee reserves storage,
   the caller owns the reservation's lifetime, and the reservation is a
   manifest-visible part of the symbol's result type.
4. **Layout stability.** Field order, padding rules and alignment are fixed by
   the target's layout profile recorded in the package receipt
   (`package-linkage-profiles-v1.md`). A layout-profile change is an
   `abiEpoch` change.
5. **No hidden state.** Portable calls may not read ambient globals declared
   in another artifact unless the symbol manifest declares the global.

## 4. Ownership transfer

1. Every parameter and result carries an ownership mode: `borrow`, `own`,
   `move-out`. The mode is part of the manifest line's type syntax
   (e.g. `own<T>`, `&mut<T>`); a manifest without modes is a v0 manifest and
   diffs conservatively (any mode change = incompatible).
2. Closure captures cross the boundary per
   `callable-owned-closure-abi-v1.md`: an owned closure transfers its captures
   exactly once; a borrowed closure's lifetime is bounded by the call.
3. Ownership transfer is checked statically before any dynamic linkage; the
   ABI checker's job is to reject manifest drift, not to re-derive modes.

## 5. Reservation protocol

For aggregates and actor payloads:

1. Caller requests a reservation of the concrete shape from the callee's
   reservation entry (or the runtime allocator under a declared budget).
2. Callee fills the reservation; the caller retires it. Physical retirement
   before reuse obeys the runtime loop safety rules
   (atto-common-source `runtime-loop-safety-v1.md`).
3. A reservation that spans an actor suspension point is fenced by the
   generation identity (borrow-checker #117): a stale-generation reservation
   is rejected, not reallocated silently.

## 6. Error propagation

1. Portable calls return a status code in a reserved register; the
   compiler-owned status/out ABI follows forge #918. Error payloads are
   reservation-based, never hidden pointers.
2. Cancellation of an in-flight portable call settles the reservation exactly
   once (task/actor future semantics, atto-common-source).
3. Panic/abort does not cross the portable boundary: a portable callee
   reports failure through the status channel; `atto-c` may trap per host
   convention, declared in the manifest.

## 7. Actor message ABI rules

1. Message payloads serialize under the reservation protocol; the message
   ABI is versioned by `abiEpoch` (deploy-stack envelope).
2. A spawn/continuation entry (`atto-actor`) declares its payload shape in
   the manifest; a shape change requires a new epoch and a compatible
   migration path.
3. CONTROL messages use a fixed zero-payload shape and never migrate epochs
   within a wave (hot-upgrade v1).

## 8. Manifest and checker obligations

1. Every backend emits a symbol manifest in this repo's four-field format
   plus ownership modes and reservation markers; CI diffs candidate vs
   baseline on every release build.
2. Removed symbols and any convention/parameter/result/mode change are
   incompatible (exit 1); new symbols are allowed (existing checker rule).
3. Object-file extraction and binary layout verification extend the checker
   without changing the format ("Future work" in this repo's README).
4. Evidence binds to the exact build identity — no ABI claims from stale
   heads.

## 9. Out of scope

- Mailbox delivery ordering (message ABI envelope, deploy-stack).
- JIT/runtime reflection ABI.
- HDL/sealed-profile linkage (static-only per linkage profiles).