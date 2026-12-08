# Validate and normalize correlated tooling events

The Rust library decodes revisioned actor event envelopes and checks monotonic ticks, unique event IDs and causal references to earlier records. The CLI prints a canonical text encoding after the full input validates.

## Input

Event rows use `v1 TICK ID ACTOR KIND CAUSE`. IDs are positive. Actor identifiers use letters, digits, underscore, hyphen or period. Kinds are `send`, `receive` and `timer`. Use `-` for an absent cause.

## Run

```sh
cargo run --locked < examples/events.txt
```

Expected stdout:

```text
v1 1 10 publisher send -
v1 2 11 worker receive 10
v1 2 12 worker timer 11
```

Valid streams exit 0. Unknown versions or invalid records exit 2.

Run the Rust tests with `cargo test --locked`.

## Future work

This is a standalone fixture format. Compiler adapters, source-fact schemas and shared protocol adoption are future work.

## Input limits

Standard input is limited to 1 MiB.

## Repository-specific AI execution handoff (proposed)

### Scope and ownership

Own versioned tooling interchange, not compiler semantics or transport authority. Existing v1 actor event grammar remains compatible; integration contract is proposed.

### Architecture and integration

Proposed schema, codec, validation and adapter modules; coordinate with atto-tooling-core.rs, atto-index.rs, atto-tooling-conformance and compiler-owned fact exporters. Review #5 migration and #6 semantic completion before adopting shared fields. Proposed paths are not assertions about the current tree. Inspect existing source and reuse existing code before introducing new modules.

### Phased delivery

- [ ] Pin v1 canonical vectors.
- [ ] Define revision-bound fact envelopes and completeness markers.
- [ ] Add strict readers and bounded transport.
- [ ] Build real adapters and stale revision negative controls.
- [ ] Qualify migration, replay and schema compatibility.

### Acceptance and verification

Reject unknown versions, duplicate identities, future causes and mismatched revisions without partial output. Canonicalization must be deterministic; no claimed compiler facts without pinned provenance. Separate optional semantic-completion research from core interchange.

Run applicable locked Rust tests, formatting and strict lint checks; record actual commands, toolchain, exact head/tree, test counts, negative controls and results. Record compiler parity separately for Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime when applicable. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance). Host tests, bounded models, solver proofs and compiled guest tests are different evidence classes. UNKNOWN and zero-step CI are not PASS.

### AI agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions; inspect current main and competing/legacy PRs. Stack dependent work, resolve conflicts semantically, and requalify changed trees. Use scoped draft PRs with evidence and explicit blockers. Alternate private CI requires independently authorized exact source/destination transfer and verified tree identity, never cross-org credentials. Do not bypass review or branch protections. Update this plan with exact evidence and next smallest independently testable slice.
