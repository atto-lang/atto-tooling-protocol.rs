# Tooling integration contract — proposed v1

Status: design proposal, not an implemented protocol or proof. The existing
standalone event fixture remains unchanged. Do not interpret fixture acceptance as
runtime instrumentation, source-level verification, or deterministic replay.

## Producers and consumers

Compiler adapters (Java, Rust, LLVM, Forge, Wasm, .NET, Cranelift, JS) own
semantic truth. Emit facts from compiler passes, not a second parser. Runtime
adapters emit actor events only when instrumentation is enabled. Consumers must
not infer facts from a missing record.

| Family | Owner | Consumers |
| --- | --- | --- |
| Symbols, spans, SSA, def-use, effects | compiler adapters | index, static analysis, diff, verifier |
| Coverage sites and counters | compiler + runtime | coverage, mutator |
| Actor events and causal edges | scheduler + runtime | tracer, debugger, replay, inspector |
| Allocation and loan observations | runtime | profiler, sanitizer, resource analyzer |
| Transition models and proof obligations | compiler + model adapters | verifier, model checker |
| Diagnostics and coordinate mapping | tooling core | CLI, IDE, offline UI, MCP |

## Identity and provenance

Every artifact manifest must identify schema family and version, producer
version, backend, target profile, exact source revision (including dirty-tree
digest where relevant), compilation configuration, and build artifact digest.
Runtime artifacts also identify run/session and instrumentation options.
No secrets, absolute user paths, or raw message payloads by default.

Use namespaced stable semantic symbol keys plus compilation-local value and site
IDs. A key is not a proof of unchanged semantics: record interface,
implementation and analysis fingerprints separately. Source spans are UTF-8
byte ranges in an identified source blob; editor coordinates are derived by
tooling core. Runtime event IDs are run-local; actor IDs include a generation
or incarnation. Clock values from different clock domains are incomparable
without an explicit mapping. Causal edges refer to existing event keys;
missing or truncated events must be reported, never invented.

## Evidence and completeness

Distinguish proven (property and assumptions), inferred (analysis and
limitations), observed (run identity and instrumentation), possible
(conservative analysis), and unknown. Keep evidence kind separate from artifact
completeness: complete within declared scope, partial, stale, unsupported,
invalid. A complete sample is not a complete execution proof.
Never treat absent coverage as zero execution unless the site inventory and
counter collection are complete. Never treat observed resource peaks as
worst-case bounds. Never claim successful replay from transcript equality alone.
A passing finite model check proves only the declared property within the
declared model and exploration bounds.

## Transport and storage

Start with bounded, versioned UTF-8 JSONL and a manifest. Define each family
separately before extending the legacy line fixture. Reject duplicate fields,
unknown required versions, invalid Unicode, non-finite or ambiguous numeric
representations, oversized records, invalid references, and integer overflow.
Allow extensions only through declared compatibility rules. Canonical bytes and
digest rules require golden vectors before adoption. Import atomically into
consumer-owned SQLite; invalid or interrupted input must not become trusted
partial evidence. Local/offline use is the default.

## Integration slices and gates

1. Protocol/core: normative manifest and source identity schema, strict readers,
   canonical vectors, coordinate mapping, malformed-input tests.
2. Index/diff: export one compiler-native symbol, span, fingerprint and effect
   manifest; compare same logical program across supported backends.
3. Tracer/replay: scheduler send/receive/timer events, causal references,
   explicit loss markers and recorded nondeterministic input metadata.
   Replay driving and divergence comparison are separate capabilities.
4. Coverage/mutator: compiler site inventory, run counters, per-mutant executed
   test receipts and invalid/equivalent/unresolved outcomes.
5. Profiler/sanitizer/resource analyzer: bounded allocation/loan events,
   declared collection completeness, actor identity and budget units.
6. Verifier/model checker: obligation/model digests, assumptions, solver version,
   bounded exploration limits, counterexamples and explicit unknown outcomes.
7. CLI/MCP/UI: query exact revision and run, surface evidence and completeness,
   no hidden execution or network requirements.

Each slice needs a valid and invalid fixture, adapter golden vectors, exact
executed commit SHA and backend/target receipts, and a regression showing that
missing or stale evidence cannot be reported as a successful result.
No-runner/no-step CI is NOT_EXECUTED. Do not claim cross-backend parity until
the same declared contract has actually executed on the applicable backends.

## Non-goals

No mandatory tooling allocation, JIT, GC, or service in production binaries.
No shared mutable global database as a correctness dependency. No claim that
every tool already consumes this protocol. Adoption requires separate reviewed
implementation PRs and executed evidence.
