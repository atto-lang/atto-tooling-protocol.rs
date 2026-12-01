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
