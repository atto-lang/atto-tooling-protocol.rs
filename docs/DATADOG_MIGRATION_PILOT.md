# Draft: Extend shared tooling protocol for incremental semantic facts

Coordinate with open #4 shared tooling integration; do not create competing protocol versions. Define proposed envelopes for source revision, UTF-8 span, syntax/semantic provenance, compiler/grammar version, dependency context, diagnostics and cancellation. A syntax-only fact is never typed evidence. Bound message bytes, nesting and batch sizes; reject malformed, stale or unknown-version facts and publish atomically after validation. Preserve existing actor-event protocol; separate message families. Acceptance: round-trip and negative fixtures, out-of-order response rejection, deterministic output and cross-tool consumer tests.

## Dependencies and gates
See [syntax agreement](https://github.com/atto-lang/atto-spec/pull/522), [native analyzer](https://github.com/atto-lang/atto-static-analysis.rs/pull/13), [benchmark protocol](https://github.com/atto-lang/atto-benchmarks/pull/16) and [incremental index](https://github.com/atto-lang/atto-index.rs/pull/132). Reconcile existing work before implementation. No implemented feature or executed-test claim.
