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

Open questions in the Discovery outputs do not stop Reconcile. Before finalizing, the model
settles each one in this order:

1. Use another selected Discovery's evidence when it answers the question.
2. Ask you. All such questions arrive in one message, each with its source, why it matters, and
   the default the model would use without an answer. You may answer product choices and
   technical facts you know.
3. Adopt the evidence-backed default and record the assumption as a caveat and risk.
4. Only when nothing settles it, list it as one specific unresolved issue.

Your answers are recorded in the contract's `answered_questions`, each citing the Discovery
question it answers, and any requirement based on one carries your exact words. The published
Discovery artifacts are never modified and never need a fresh run.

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

Each unresolved Discovery question you answered, with its source and your exact answer.

### Unresolved issues

Anything the selected Discovery evidence, your answers, and evidence-backed defaults still could
not resolve, each phrased as one specific question.

Unresolved issues inform the advisory `NOT_READY` build recommendation; they do not block publication or an explicit Build request.

## Stop boundary

The skill reports `RECONCILED`, the exact `reconciled-discovery.md` path, and a structured
`build_readiness` assessment: `READY` or `NOT_READY`, reasons, and recommended next steps.
It then stops without creating Adoption or beginning Build.

Keep the Effort ID and Reconciled document path. A later explicit Build invocation authorizes
Build against that exact artifact. A negative recommendation produces a warning, not a readiness
gate or extra approval. Build still requires nonempty auditable requirements and a valid phase
plan. When those do not exist yet, answer the listed questions and run Reconcile again over the
same Discovery directories; no fresh Discovery runs are needed.

Next when you choose to build: [Build and Audit](build-and-audit.md).
