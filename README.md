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
