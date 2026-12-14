# Rank actor mailboxes from a snapshot

Summarize mailbox occupancy from a read-only snapshot, putting the highest fill ratio first. Ties use the actor ID.

## Input

Supply one `ACTOR QUEUED CAPACITY` record per actor. Capacities are positive integers and queued counts cannot exceed capacity.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
alpha 3/4
beta 6/10
gamma 0/2
```

Run the tests with `cargo test --locked`.

## Current scope

This pass handles saved snapshots. Attaching to a running runtime and inspecting heaps or schedulers are future work.

## Input limits

Standard input is limited to 1 MiB.

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Summarizes saved mailbox occupancy snapshots; no live runtime attachment, heap or scheduler inspection. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.

## Runtime observability integration (candidate)

New library API summarizes bounded, caller-supplied typed mailbox rows by actor generation. Rejects duplicate actor identities (including mixed generations), invalid capacities and over-budget input; exact wide aggregate counts. Existing text CLI unchanged. No live attachment, heap inspection, tenant authentication or capture completeness claim.

Coordinate collection and the shared candidate event ABI with [atto-runtime-observability.rs](https://github.com/atto-lang/atto-runtime-observability.rs/pull/1). These independent host reference tests do not certify runtime capture, eBPF, compiled guest execution or backend parity. Use exact-head source-local CI; no private-source export.
