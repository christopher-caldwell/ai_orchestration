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

Unknowns are expected inputs, not a reason to stop. Assume the operator has no context: they may not have written the ticket or the code and may never have seen this part of the codebase. They will carry your questions to people who do know, so every question must make sense to someone who has not read the Discovery outputs.

Collect every `open` or historical `blocked` Question in the selected outputs, plus any material unknown the synthesis itself exposes. Settle each one in this order:

1. **Another selected output answers it.** Use that evidence and cite it normally.
2. **The evidence supports a responsible default.** Adopt it: write requirements for the default with the Discovery sources that support it, and state the assumption in `caveats`. If a different answer would materially change the build, also record an `IMPROVES_BUILD` open question whose `default_assumption` states exactly what Build will assume.
3. **No responsible default exists** and a wrong guess would make Build wrong or unsafe. Record a `REQUIRED_FOR_BUILD` open question with no default.

Keep `REQUIRED_FOR_BUILD` to the few questions without which Build would likely be wrong, usually none to three. An unknown that would not change any requirement, acceptance criterion, or condition belongs in `caveats`, not `open_questions`.

Write each open question so it can be sent as written:

- `question`: one plain-language question that stands on its own. Name the feature, screen, or behavior in words, not node IDs, file paths, or internal names without explanation. Prefer a yes/no or pick-one question with the options listed.
- `why_it_matters`: one or two sentences on what the answer changes in the delivered work.
- `who_can_answer`: the role most likely to know, such as "The ticket author" or "The owner of the billing service". Never guess a person's name.
- `default_assumption`: required for `IMPROVES_BUILD`, omitted for `REQUIRED_FOR_BUILD`.
- `source_refs`: the selected Discovery Questions or Findings it came from, when there are any.

Never write if/then/else branches for possible answers anywhere in the contract. Choose the best-supported direction; each open question already says what changes if the answer differs.

Then ask the operator once, in one message, before finalizing: required questions first, then improving ones, each with its default. Say plainly that "I don't know" is a fine answer and the rest will be packaged for them to pass on. Record each actual answer in `answered_questions` with the user's exact words, citing the unresolved Discovery Question when there is one, and drop that open question. Base any requirement on an answer through `user_clarification`, and note material dependence on an unverified user-supplied fact in `caveats`. The operator may also bring answers to open questions from an earlier Reconcile of the same outputs: record those in `answered_questions` with the original question text and no `source_ref`.

Never make "run Discovery again" a next step. A later answer needs only a new Reconcile of the same outputs.

After selecting a direction, review the assembled contract's requirements, acceptance, conditions, unchanged behavior, exclusions, evidence limits, and relevant risks together. Check the meaning supported by the selected outputs, not only whether each source ID exists. In particular, distinguish a health predicate, a real check that verifies correct handling of the observed response, and a completion gate requiring the external target to respond healthy. A passing acceptance command does not by itself identify which assertion it contains. Preserve qualified exclusions rather than turning "not without X" into "never" or assuming X automatically authorizes a remedy. Keep binding obligations in requirements, acceptance, and conditions; risks and caveats may explain their consequences but cannot waive or create them.

When a known limitation intersects acceptance, state the supported disposition and its completion consequence. Preserve a hard external prerequisite when selected evidence or user authority establishes it, even if its result remains pending; future failure alone does not make synthesis unready. Preserve a response-handling boundary when that is what the authority establishes, without adding an external-success gate. If a material user-owned choice remains, ask and record its actual answer under the authority rules above. If settlement instead needs engineering evidence the user cannot supply and no responsible default exists, record it as a `REQUIRED_FOR_BUILD` open question; do not obtain new evidence inside Reconcile or treat a later Planner report as a Discovery source. Do not require fresh approval when existing authority settles the meaning or proof that all future checks will pass.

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
  "open_questions": [{
    "id": "OQ-1",
    "priority": "IMPROVES_BUILD",
    "question": "Should exported reports keep today's column order, or sort columns alphabetically?",
    "why_it_matters": "Downstream spreadsheets may depend on the current order.",
    "who_can_answer": "The ticket author",
    "default_assumption": "Keep today's column order.",
    "source_refs": [{"discovery_artifact_id": "discovery-...", "node_id": "Q-2"}]
  }],
  "answered_questions": [{
    "id": "A-1",
    "source_ref": {"discovery_artifact_id": "discovery-...", "node_id": "Q-3"},
    "question": "The question as it was asked.",
    "user_answer": "The user's exact answer."
  }]
}
```

The requirements must exhaustively decompose every binding, implementation-affecting obligation and include precise acceptance criteria and conditions. Preserve intentionally unchanged behavior, evidence mapping, experiment summaries and limitations, credible disagreement, risks, compatibility concerns, caveats, and useful advisory suggestions. Include a rejected alternative only when selected Discovery evidence actually established that competing direction; cite that evidence. Do not invent hypothetical alternatives to make the artifact look complete. Use an empty `rejected_alternatives` array when no meaningful competing direction was established. Use empty arrays when another category genuinely has nothing to report; do not omit fields.

Ordinary requirements, evidence synthesis, rejected alternatives, and technical suggestions may cite only the exact selected Discovery artifacts, and referenced node IDs must exist. Never set `requirement.governing` or `frozen_user_constraint`; Rust adds frozen constraints mechanically. An actual Reconcile-time user answer may instead authorize a requirement with empty `source_refs` and `user_clarification` containing the exact answer. It cannot also cite Discovery sources. An `answered_questions` entry with a `source_ref` must cite an `open` or historical `blocked` Question node in a selected output. Use empty `open_questions` and `answered_questions` arrays when there is nothing to report.

Do not submit `build_readiness` or `blocking_issues`. Rust derives the advisory `READY` / `NOT_READY` recommendation and its next steps from `open_questions` and the requirements, for example "Once you answer OQ-1 and OQ-2, this can go to Build. If you also answer OQ-3, the Build will be better; otherwise it assumes the stated defaults." Readiness never blocks publication and cannot veto an explicit Build request with a valid execution contract. Do not fabricate binding requirements to imply readiness.

Rust deterministically renders `reconciled-discovery.md` from this contract. Do not submit separate specification Markdown. Technical suggestions remain advisory; make an architectural property binding only when it must be audited.

Finalize against the same exact IDs:

```sh
orchestrate --root "<root>" reconcile finalize --effort "<effort>" \
  --discovery "<artifact-1>" --discovery "<artifact-2>" \
  --bundle "<absolute path to reconcile-proposal.json>"
```

After finalization succeeds, report `RECONCILED`, the coherent next step, the exact absolute `reconciled-discovery.md` path, and the published `build_readiness` next steps word for word. Then stop. Do not inspect code, create Adoption, ask for Build approval, or start Build.

For `READY`, print the exact Build handoff:

```text
Result: <one coherent next step>
Build recommendation: READY (advisory)
Would improve Build: <published IMPROVES_BUILD sentence, if any>
Artifact: <actual absolute reconciled-discovery.md path>
Next:
$build "/absolute/path/to/reconciled-discovery.md" and scaffold the Build. You are authorized to run the Build scaffold operation for this effort.
```

For `NOT_READY`, lead with the published sentence naming which answers unlock Build, then the open questions grouped by who can answer them, each with why it matters and any default, so the operator can pass them on as written. Say that bringing the answers to a new Reconcile of the same outputs is enough; no fresh Discovery runs are needed. Explain that the recommendation is advisory: the user may explicitly request Build with nonempty auditable requirements and a valid phase plan. Never claim readiness or authorize Build automatically. If finalization fails, report the failure without inventing a published artifact or outcome.

The scaffold authorization authorizes preparation only, never Build execution or the driver.
