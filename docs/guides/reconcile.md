# Reconcile

Reconcile turns the independent Discovery results you select into one final decision contract.
Exact model instructions are `orchestrate reconcile guide`.

It is intentionally a separate model phase: it analyzes the Discovery outputs deeply, but it does
not reopen the repository or perform another investigation. That repository-access boundary is a
model instruction; Rust mechanically limits admissible Reconcile evidence to the selected artifact
lineage but does not sandbox the model's filesystem.

Its only engineering evidence is the selected finalized Discovery outputs. Frozen explicit
constraints remain direct user authority and are mechanically preserved as governing requirements;
the frozen request and context may establish the effort's goal, identity, and lineage. Neither is a
second source of engineering investigation. A Reconcile-time user clarification is also direct user
authority, not engineering evidence.

## Run Reconcile

Collect at least two `RECONCILIATION_READY` Discovery directories (historical ready or blocked outputs also work), then open a fresh model window.

## Unknowns

Open questions in the Discovery outputs do not stop Reconcile, and Reconcile assumes you may
have no context for the ticket or the code. For each unknown, the model:

1. uses another selected Discovery's evidence when it answers the question;
2. otherwise adopts the evidence-backed default and, if a real answer would change the build,
   records an **improves Build** question that states the default Build will assume;
3. only when no responsible default exists, records a **needed for Build** question.

It then asks you once, in one message, needed questions first. "I don't know" is a fine answer.
Anything you can't answer stays in the document for you to pass on.

Every open question is written to be sent as written: plain language, why it matters, who is
likely to know (a role such as "The ticket author"), and the default when there is one. The
document never lays out if/then/else branches for possible answers.

When you get answers from the people who know, run Reconcile again over the same Discovery
directories and paste the questions with their answers. They are recorded in
`answered_questions` with your exact words. The published Discovery artifacts are never modified
and never need a fresh run.

Invoke:

```text
$reconcile   "/path/to/discovery-1"   "/path/to/discovery-2"   "/path/to/discovery-3"
```

Add as many Discovery directories as you want considered.

Only the directories you explicitly pass are part of this Reconcile run.

## What it does

Reconcile compares the selected Discoveries and produces one **Reconciled Discovery**.
It also checks that combining their requirements, acceptance criteria, exclusions, and known
limitations preserves the meaning the selected outputs support. A passing live acceptance command
does not alone say whether an external target must respond healthy or whether its observed response
must be classified correctly. A supported hard gate can remain pending and be preserved in synthesis; an unresolved material decision or missing engineering evidence cannot be filled in by
Reconcile's own investigation.

The result must converge on one coherent next step and may:

- combine complementary findings;
- treat different wording as the same finding;
- keep a strong finding that only one Discovery found;
- surface genuine disagreement or missing information;
- ask you a material intent question only when the selected Discoveries genuinely cannot settle it.

That question is exceptional recovery: Discovery should ideally have surfaced it earlier. Repeated
Reconcile questions signal Discovery coverage or guidance to improve, not a conversational phase to
extend.

## What the output means

The Reconciled Discovery contains:

### What's needed to build

At the top of the document, the advisory `READY` / `NOT_READY` recommendation, worked out by
Rust from the open questions, in sentences such as:

> Once you answer OQ-1 and OQ-2, this can go to Build. If you also answer OQ-3, the Build will be
> better; otherwise it assumes the stated defaults.

### Questions to pass on

The open questions grouped by who can answer them, each standing on its own so a group can be
forwarded as written.

### Core result

The concise answer to:

> What are we actually going to do?

### Binding requirements

The auditable obligations Build must satisfy.

These are what Audit checks later.

### Advisory technical suggestions

Useful implementation direction found during Discovery.

Build may use them as a starting point, but they are not mandatory unless the underlying property
also appears as a binding requirement.

### Questions answered at Reconcile

Each question you answered, with its source and your exact answer.

Needed-for-Build questions make the recommendation `NOT_READY`; they do not block publication or
an explicit Build request.

## Stop boundary

The skill reports `RECONCILED`, the exact `reconciled-discovery.md` path, and a structured
`build_readiness` assessment: `READY` or `NOT_READY`, reasons, and recommended next steps.
It then stops without creating Adoption or beginning Build.

Keep the Effort ID and Reconciled document path. A later explicit Build invocation authorizes
Build against that exact artifact. A negative recommendation produces a warning, not a readiness
gate or extra approval. Build still requires nonempty auditable requirements and a valid phase
plan. When those do not exist yet, get answers to the needed-for-Build questions and run
Reconcile again over the same Discovery directories; no fresh Discovery runs are needed.

Next when you choose to build: [Build and Audit](build-and-audit.md).
