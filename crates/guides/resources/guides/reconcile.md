# Reconcile

Input is two or more explicitly supplied finalized Discovery output directories. Resolve that exact set before semantic work:

1. Read only the supplied Discovery directories.
2. Read each directory's `manifest.json` and `run.json` to derive its exact artifact ID.
3. Derive the common Orchestrate root and effort information from those supplied directories.
4. Confirm that every supplied artifact resolves to one common frozen effort, context, and baseline.
5. Only then call `reconcile inputs` with those exact artifact IDs.

Do not infer another Discovery artifact, choose a latest run, or scan for additional eligible Discoveries. Only explicitly supplied inputs belong to this Reconcile.

```sh
orchestrate --root "<root>" reconcile inputs --effort "<effort>" \
  --discovery "<artifact-1>" --discovery "<artifact-2>"
```

Require `kind: discovery`, outcome `RECONCILIATION_READY` (or historical `IMPLEMENTATION_READY` / `BLOCKED`), and one common effort, context, and frozen baseline. Read each selected bundle's `manifest.json`, `run.json`, `discovery.json`, `technical-spec.md`, and public evidence graph. Use its stable source label—such as `claude_ab12cd34` or `codex_ef56ab78`—when discussing agreement or disagreement, and preserve the label-to-artifact mapping.

Reconcile is synthesis only. Its engineering evidence is exactly the selected finalized public Discovery outputs. Frozen explicit constraints are direct pre-existing user authority: Rust mechanically preserves them as governing requirements, but they are not engineering evidence. The frozen request and context may be used only for goal/context, identity, lineage, and confirming the selected artifacts answer the same frozen effort; do not reinterpret them as a source of technical investigation. A Reconcile-time user answer is direct user authority, not engineering evidence. Do not inspect the target repository, any Discovery `source/` workspace, private chats, mutable workspaces, tests, Git history, vendor documentation, or the web. Do not run tests or experiments, and do not introduce a technical theory from outside the supplied outputs. Other store metadata may be used only for identity, lineage, baseline, and artifact validation.

Answer: **given only these Discovery outputs, what do they collectively establish, and what is the best-supported direction?** Produce one coherent next step and do the most you can with what the supplied outputs establish. Never make "run Discovery again" the result: settle unknowns here through user answers, evidence-backed defaults, or a short list of specific remaining questions. Compare agreement, evidence quality, applicability, limitations, and disagreement; agreement count is informative but is not voting. `experiment` is not an automatic winner over `inspection` or `corroborated`. Evaluate whether an experiment tested the disputed claim, used a representative fixture, encoded the answer, omitted variables, overreached its observation, or conflicts with other strong evidence. When summarizing verification methods, preserve the classifications recorded by the cited Discovery findings. You may evaluate evidence strength, relevance, limitations, and quality, but must not relabel an inspection as an experiment or otherwise upgrade a recorded method.

For every `evidence_synthesis` entry, set `verification_methods` to the distinct classifications of its directly cited Finding nodes, exactly. A direct Finding citation has both a selected `discovery_artifact_id` and that artifact's Finding `node_id`; do not infer methods from other nodes, other Findings in the artifact, or dependencies. Artifact-only citations and citations to Questions, Decisions, or Requirements may be used for context, but do not grant a verification method. When an entry has no direct Finding citations, use `"verification_methods": []`; rendered output will state that the entry is not attributed to specific Finding nodes. Rejected and invalidated Findings may still be cited and retain their recorded classification.

With exactly two inputs, never invent a majority or choose by model identity. Choose the better-supported direction when the evidence distinguishes them. If a genuine material tie or missing user-authority choice remains, ask the user before finalization and record the answer through `user_clarification`. If competent Discovery should have surfaced the question, identify it as a Discovery coverage failure. User answers are direct authority, not new engineering evidence. When an answer is unavailable, settle the unknown under the rules below instead of guessing silently or stopping.

Unknowns are expected inputs, not a reason to stop. Before finalization, collect every `open` or historical `blocked` Question in the selected outputs, plus any material unknown the synthesis itself exposes. Settle each one in this order:

1. **Another selected output answers it.** Use that evidence and cite it normally.
2. **The user can answer it.** Ask in this conversation, once, with every such question in one message. For each, give the source label and node ID, why the answer matters, and the evidence-backed default you would use without an answer. The user may answer product choices and technical facts they know; an answer is direct user authority, not verified engineering evidence. Record each actual answer in `answered_questions`, citing the unresolved Question node, with the user's exact words. Base any requirement on it through `user_clarification`, and note material dependence on an unverified user-supplied fact in `caveats`.
3. **The evidence supports a responsible default.** Adopt it: write the requirement for the default with the Discovery sources that support it, and state the assumption in `caveats` and its consequence in `implementation_risks`.
4. **Nothing settles it.** Only then record it in `blocking_issues` as one specific question, naming the decision or evidence that would settle it.

An unknown that changes no requirement, acceptance criterion, or condition belongs in `caveats`, not `blocking_issues`. Never recommend fresh Discovery runs or list generic homework: a later answer needs only a new Reconcile of the same outputs, recorded in `answered_questions`.

After selecting a direction, review the assembled contract's requirements, acceptance, conditions, unchanged behavior, exclusions, evidence limits, and relevant risks together. Check the meaning supported by the selected outputs, not only whether each source ID exists. In particular, distinguish a health predicate, a real check that verifies correct handling of the observed response, and a completion gate requiring the external target to respond healthy. A passing acceptance command does not by itself identify which assertion it contains. Preserve qualified exclusions rather than turning "not without X" into "never" or assuming X automatically authorizes a remedy. Keep binding obligations in requirements, acceptance, and conditions; risks and caveats may explain their consequences but cannot waive or create them.

When a known limitation intersects acceptance, state the supported disposition and its completion consequence. Preserve a hard external prerequisite when selected evidence or user authority establishes it, even if its result remains pending; future failure alone does not make synthesis unready. Preserve a response-handling boundary when that is what the authority establishes, without adding an external-success gate. If a material user-owned choice remains, ask and record its actual answer under the authority rules above. If settlement instead needs engineering evidence the user cannot supply and no responsible default exists, name the specific missing question in `blocking_issues`; do not obtain new evidence inside Reconcile or treat a later Planner report as a Discovery source. Do not require fresh approval when existing authority settles the meaning or proof that all future checks will pass.

Write `reconcile-proposal.json` outside the repository and published bundles. It is the single authoritative structured contract. Include:

```json
{
  "core_result": "One clear selected direction.",
  "problem": "The original problem as established by Discovery.",
  "product_behavior_changed": ["..."],
  "product_behavior_unchanged": ["..."],
  "technical_behavior_changed": ["..."],
  "technical_behavior_unchanged": ["..."],
  "requirements": [{
    "requirement": {"id": "R-1", "text": "Binding behavior.", "acceptance": "Precise verification.", "condition": null, "governing": false},
    "source_refs": [{"discovery_artifact_id": "discovery-...", "node_id": "R-1"}]
  }],
  "evidence_synthesis": [{
    "id": "E-1",
    "conclusion": "Significant conclusion.",
    "source_refs": [{"discovery_artifact_id": "discovery-...", "node_id": "F-1"}],
    "verification_methods": ["experiment"],
    "evidence_summary": "What the selected evidence establishes and why it applies.",
    "limitations": "What it does not establish and remaining assumptions."
  }],
  "disagreements": ["Important disagreement and its disposition."],
  "rejected_alternatives": [{
    "direction": "Strongest rejected direction.",
    "reason": "Why the selected direction is better supported.",
    "source_refs": [{"discovery_artifact_id": "discovery-...", "node_id": "F-2"}]
  }],
  "implementation_risks": ["..."],
  "compatibility_concerns": ["..."],
  "caveats": ["..."],
  "technical_suggestions": [{
    "id": "TS-1",
    "text": "Advisory implementation direction.",
    "source_refs": [{"discovery_artifact_id": "discovery-...", "node_id": "F-3"}]
  }],
  "blocking_issues": [],
  "answered_questions": [{
    "id": "A-1",
    "source_ref": {"discovery_artifact_id": "discovery-...", "node_id": "Q-2"},
    "question": "The unresolved Discovery question.",
    "user_answer": "The user's exact answer."
  }],
  "build_readiness": {
    "status": "READY",
    "reasons": [],
    "recommended_next_steps": ["Prepare phases and explicitly request Build when desired."]
  }
}
```

The requirements must exhaustively decompose every binding, implementation-affecting obligation and include precise acceptance criteria and conditions. Preserve intentionally unchanged behavior, evidence mapping, experiment summaries and limitations, credible disagreement, risks, compatibility concerns, caveats, and useful advisory suggestions. Include a rejected alternative only when selected Discovery evidence actually established that competing direction; cite that evidence. Do not invent hypothetical alternatives to make the artifact look complete. Use an empty `rejected_alternatives` array when no meaningful competing direction was established. Use empty arrays when another category genuinely has nothing to report; do not omit fields.

Ordinary requirements, evidence synthesis, rejected alternatives, and technical suggestions may cite only the exact selected Discovery artifacts, and referenced node IDs must exist. Never set `requirement.governing` or `frozen_user_constraint`; Rust adds frozen constraints mechanically. An actual Reconcile-time user answer may instead authorize a requirement with empty `source_refs` and `user_clarification` containing the exact answer. It cannot also cite Discovery sources. Each `answered_questions` entry must cite an `open` or historical `blocked` Question node in a selected output; use an empty array when no question was answered here.

Use `NOT_READY` with substantive reasons and recommended next steps when requirements are absent or material unknowns remain. Each next step names a specific question or decision; never recommend fresh Discovery runs. `blocking_issues` records unresolved issues for compatibility; it never blocks publication. Readiness is advisory and cannot veto an explicit Build request with a valid execution contract. Do not fabricate binding requirements to imply readiness.

Rust deterministically renders `reconciled-discovery.md` from this contract. Do not submit separate specification Markdown. Technical suggestions remain advisory; make an architectural property binding only when it must be audited. A non-empty `blocking_issues` list is reserved for a material issue that cannot responsibly be resolved from selected evidence, user authority, or an evidence-backed default.

Finalize against the same exact IDs:

```sh
orchestrate --root "<root>" reconcile finalize --effort "<effort>" \
  --discovery "<artifact-1>" --discovery "<artifact-2>" \
  --bundle "<absolute path to reconcile-proposal.json>"
```

After finalization succeeds, report `RECONCILED`, the coherent next step, exact absolute `reconciled-discovery.md` path, readiness recommendation, reasons, and recommended next steps. Then stop. Do not inspect code, create Adoption, ask for Build approval, or start Build.

For `READY`, print the exact Build handoff:

```text
Result: <one coherent next step>
Build recommendation: READY (advisory)
Artifact: <actual absolute reconciled-discovery.md path>
Next:
$build "/absolute/path/to/reconciled-discovery.md" and scaffold the Build. You are authorized to run the Build scaffold operation for this effort.
```

For `NOT_READY`, report each unresolved issue and the specific answer or evidence that would settle it, and say that answering needs only a new Reconcile of the same outputs, not fresh Discovery runs. Explain that the recommendation is advisory: the user may explicitly request Build with nonempty auditable requirements and a valid phase plan. Never claim readiness or authorize Build automatically. If finalization fails, report the failure without inventing a published artifact or outcome.

The scaffold authorization authorizes preparation only, never Build execution or the driver.
