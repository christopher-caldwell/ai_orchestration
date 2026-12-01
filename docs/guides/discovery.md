# Discovery

Discovery is the investigation phase. Exact model instructions are `orchestrate discovery guide`.

The easiest way to use it is to open several fresh model windows and give each one the same
prepared request.

## Run one Discovery

In a fresh model window:

```text
$discovery "/absolute/path/to/request.prepared.md"
```

Then let it work.

The skill handles the Orchestrate CLI, creates its own isolated frozen source checkout, investigates
the repository, writes the evidence graph and technical specification, validates them, and
finalizes the result.

You do not need to initialize an effort or prepare a workspace manually.

## Run several independently

Three independent Discoveries are the normal default. Run additional independent Discoveries when
you deliberately want broader investigation or additional corroboration:

```text
Window 1 → $discovery "/same/request.prepared.md"
Window 2 → $discovery "/same/request.prepared.md"
Window 3 → $discovery "/same/request.prepared.md"
Window N → $discovery "/same/request.prepared.md"
```

Do not share one Discovery's conclusions with another. Their independence is useful.

## Questions are normal

Discovery may ask you a question when an unresolved decision could materially change what should
be built.

Answer that model window normally.

The answer stays inside that active Discovery run. Do not rewrite the prepared request or re-run
initialization under the same effort slug; the prepared request is immutable for that effort.

A Discovery finishes as `RECONCILIATION_READY` once its evidence and unknowns are usable for
synthesis. Unresolved questions document uncertainty, impact, and needed answers or evidence;
they do not block publication. Discovery assumes you may have no context for the ticket or the
code: it investigates code and history questions itself and asks you, once, only what a requester
could plausibly know. "I don't know" is a fine answer. Anything still open is written up with who
is likely to know and the default it recommends, and can be answered during Reconcile instead of
in a fresh run.

## What to save

When a Discovery finishes, it reports:

```text
run ID
human source label
artifact ID
outcome
published Discovery directory
```

For normal usage, save the **published Discovery directory**.

That directory is what you pass to Reconcile.

Pass `RECONCILIATION_READY` Discoveries to Reconcile. Historical `IMPLEMENTATION_READY` and
`BLOCKED` artifacts are also accepted, recovering their evidence without rerunning discovery.

## What Discovery produces internally

Each run records:

```text
Question
Finding
Decision
Requirement
```

plus a self-contained `technical-spec.md`.

Each finding records whether it was established by inspection, corroborated evidence, or a
controlled experiment. Experiments are reported with their setup, observation, scope, and limits;
the classification is not a score and does not automatically outrank other evidence.

You do not need to inspect those files during normal usage. They exist so Reconcile can deeply
analyze the finished Discovery without reopening the repository.

Before publication, Discovery reviews the specification and graph together for consistent
references, evidence, decisions, and limitations. Passing structural validation does not replace
that review. Acceptance must say whether a real check verifies correct handling of its observed
result or requires a particular successful external result; a health predicate alone does not
settle that question. Preserve conditions on scope exclusions and explain how known limitations
affect completion. Deferred findings may remain useful without creating implementation requirements.

Next: [Reconcile](reconcile.md).
