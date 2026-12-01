//! Versioned public contracts for Orchestrate phase boundaries.

use std::collections::HashSet;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Deserializer, Serialize, de::Visitor};
use sha2::{Digest, Sha256};

pub const SCHEMA_VERSION: u32 = 6;
pub const STORE_FORMAT_VERSION: u32 = 6;
pub const PRODUCT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ArtifactRef {
    pub kind: ArtifactKind,
    pub artifact_id: String,
    pub digest: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Discovery,
    ReconciledDiscovery,
    Adoption,
    Implementation,
    Audit,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PayloadDigest {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Provenance {
    pub host: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub model_effort: Option<String>,
    pub guide_digest: String,
    pub independence: Independence,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Independence {
    InputExcluded,
    Compromised,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    Ticket,
    Freeform,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DiscoveryRun {
    pub run_id: String,
    pub phase: String,
    pub effort_id: String,
    pub context_id: String,
    pub request_kind: RequestKind,
    pub baseline_commit: String,
    pub baseline_tree: String,
    pub host: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub model_effort: Option<String>,
    pub independence: Independence,
    pub guide_digest: String,
    pub source_label: String,
}

impl DiscoveryRun {
    pub fn provenance(&self) -> Provenance {
        Provenance {
            host: self.host.clone(),
            provider: self.provider.clone(),
            model: self.model.clone(),
            model_effort: self.model_effort.clone(),
            guide_digest: self.guide_digest.clone(),
            independence: self.independence.clone(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Envelope {
    pub schema_version: u32,
    pub kind: ArtifactKind,
    pub artifact_id: String,
    pub run_id: String,
    pub project_id: String,
    pub effort_id: String,
    pub outcome: String,
    pub created_at_ms: u128,
    pub finalized_at_ms: u128,
    pub producer_version: String,
    pub parents: Vec<ArtifactRef>,
    pub payloads: Vec<PayloadDigest>,
    pub provenance: Provenance,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Requirement {
    pub id: String,
    pub text: String,
    pub acceptance: String,
    #[serde(default)]
    pub condition: Option<String>,
    #[serde(default)]
    pub governing: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Question,
    Finding,
    Decision,
    Requirement,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStatus {
    Open,
    Answered,
    NoChange,
    Blocked,
    Accepted,
    Rejected,
    Invalidated,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    Inspection,
    Corroborated,
    Experiment,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct EvidenceNode {
    pub id: String,
    pub kind: EvidenceKind,
    pub status: EvidenceStatus,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub mandatory: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub verification: Option<Verification>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DiscoverySummary {
    pub context_id: String,
    pub baseline_commit: String,
    pub baseline_tree: String,
    pub outcome: String,
    pub node_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DiscoverySourceRef {
    pub discovery_artifact_id: String,
    #[serde(default)]
    pub node_id: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ReconciledRequirement {
    pub requirement: Requirement,
    #[serde(default)]
    pub source_refs: Vec<DiscoverySourceRef>,
    #[serde(default)]
    pub user_clarification: Option<String>,
    #[serde(default)]
    pub frozen_user_constraint: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct TechnicalSuggestion {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub source_refs: Vec<DiscoverySourceRef>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct EvidenceSynthesis {
    pub id: String,
    pub conclusion: String,
    pub source_refs: Vec<DiscoverySourceRef>,
    pub verification_methods: Vec<Verification>,
    pub evidence_summary: String,
    pub limitations: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct RejectedAlternative {
    pub direction: String,
    pub reason: String,
    pub source_refs: Vec<DiscoverySourceRef>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DiscoveryAttribution {
    pub discovery_artifact_id: String,
    pub label: String,
    pub host: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub model_effort: Option<String>,
}
/// An unresolved question answered by the user during Reconcile, so the published Discovery
/// never needs a fresh run to settle it. `source_ref` cites the unresolved Discovery Question when
/// there is one; questions raised by an earlier Reconcile of the same outputs have none.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AnsweredQuestion {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<DiscoverySourceRef>,
    pub question: String,
    pub user_answer: String,
}

/// How much an unanswered question holds back Build.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QuestionPriority {
    /// No responsible default exists; a wrong guess would make Build wrong or unsafe.
    RequiredForBuild,
    /// Build proceeds on the stated default; an answer makes the result better.
    ImprovesBuild,
}

/// A self-contained question the operator can pass, as written, to someone with the context.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OpenQuestion {
    pub id: String,
    pub priority: QuestionPriority,
    pub question: String,
    pub why_it_matters: String,
    pub who_can_answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_assumption: Option<String>,
    #[serde(default)]
    pub source_refs: Vec<DiscoverySourceRef>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BuildReadinessStatus {
    Ready,
    NotReady,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BuildReadiness {
    pub status: BuildReadinessStatus,
    pub reasons: Vec<String>,
    pub recommended_next_steps: Vec<String>,
}

/// Recognized completed contracts, including immutable historical publications.
pub fn is_reconciled_outcome(outcome: &str) -> bool {
    matches!(outcome, "RECONCILED" | "IMPLEMENTATION_READY" | "BLOCKED")
}

impl ReconciledDiscovery {
    pub fn readiness_for_outcome(&self, outcome: &str) -> BuildReadiness {
        if self.build_readiness.is_none() && outcome == "BLOCKED" {
            let mut issues = self.blocking_issues.clone();
            if issues.is_empty() {
                issues.push("Historical reconciliation was published as BLOCKED.".into());
            }
            return BuildReadiness::from_issues(&issues, !self.requirements.is_empty());
        }
        self.readiness()
    }

    /// Historical documents omit the assessment; derive advice without rewriting them.
    pub fn readiness(&self) -> BuildReadiness {
        self.build_readiness.clone().unwrap_or_else(|| {
            BuildReadiness::assess(
                &self.open_questions,
                &self.blocking_issues,
                !self.requirements.is_empty(),
            )
        })
    }
}

/// "OQ-1", "OQ-1 and OQ-2", "OQ-1, OQ-2, and OQ-3".
fn join_ids(questions: &[&OpenQuestion]) -> String {
    let ids: Vec<&str> = questions.iter().map(|q| q.id.as_str()).collect();
    match ids.as_slice() {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

impl BuildReadiness {
    pub fn from_issues(issues: &[String], has_requirements: bool) -> Self {
        Self::assess(&[], issues, has_requirements)
    }

    /// Derive advice mechanically, so the summary always matches the recorded questions.
    pub fn assess(questions: &[OpenQuestion], issues: &[String], has_requirements: bool) -> Self {
        let required: Vec<&OpenQuestion> = questions
            .iter()
            .filter(|q| q.priority == QuestionPriority::RequiredForBuild)
            .collect();
        let improves: Vec<&OpenQuestion> = questions
            .iter()
            .filter(|q| q.priority == QuestionPriority::ImprovesBuild)
            .collect();
        let mut reasons: Vec<String> = required
            .iter()
            .map(|q| format!("{} is unanswered: {}", q.id, q.question))
            .collect();
        reasons.extend(issues.iter().cloned());
        if !has_requirements {
            reasons.push("No actionable binding requirements have been established.".into());
        }
        let ready = reasons.is_empty();
        let mut steps = Vec::new();
        if !required.is_empty() {
            steps.push(format!(
                "Once you answer {}, this can go to Build.",
                join_ids(&required)
            ));
        } else if !ready {
            steps.push("Answer the unresolved issues in this assessment.".into());
        }
        if !improves.is_empty() {
            steps.push(format!(
                "If you {}answer {}, the Build will be better; otherwise it assumes the stated defaults.",
                if required.is_empty() { "" } else { "also " },
                join_ids(&improves)
            ));
        }
        if ready {
            steps.push(
                "Prepare a valid phase plan and explicitly request Build when desired.".into(),
            );
        } else {
            steps.push("Bring the answers to a new Reconcile of the same Discovery outputs; no fresh Discovery runs are needed.".into());
            if has_requirements {
                steps.push("Alternatively, explicitly request Build now and accept the listed unknowns as risks.".into());
            }
        }
        Self {
            status: if ready {
                BuildReadinessStatus::Ready
            } else {
                BuildReadinessStatus::NotReady
            },
            reasons,
            recommended_next_steps: steps,
        }
    }

    pub fn warning(&self) -> Option<String> {
        (self.status == BuildReadinessStatus::NotReady).then(|| format!(
            "Warning: reconciliation recommends NOT_READY for Build: {}. Next steps: {}. An explicit request may proceed with a valid execution contract.",
            self.reasons.join("; "), self.recommended_next_steps.join("; ")))
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReconcileProposal {
    pub core_result: String,
    pub problem: String,
    pub product_behavior_changed: Vec<String>,
    pub product_behavior_unchanged: Vec<String>,
    pub technical_behavior_changed: Vec<String>,
    pub technical_behavior_unchanged: Vec<String>,
    pub requirements: Vec<ReconciledRequirement>,
    pub evidence_synthesis: Vec<EvidenceSynthesis>,
    pub disagreements: Vec<String>,
    pub rejected_alternatives: Vec<RejectedAlternative>,
    pub implementation_risks: Vec<String>,
    pub compatibility_concerns: Vec<String>,
    pub caveats: Vec<String>,
    #[serde(default)]
    pub technical_suggestions: Vec<TechnicalSuggestion>,
    #[serde(default)]
    pub open_questions: Vec<OpenQuestion>,
    #[serde(default)]
    pub answered_questions: Vec<AnsweredQuestion>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ReconciledDiscovery {
    pub reconciled_id: String,
    pub context_id: String,
    pub baseline_commit: String,
    pub baseline_tree: String,
    pub goal: String,
    pub core_result: String,
    pub problem: String,
    pub product_behavior_changed: Vec<String>,
    pub product_behavior_unchanged: Vec<String>,
    pub technical_behavior_changed: Vec<String>,
    pub technical_behavior_unchanged: Vec<String>,
    pub requirements: Vec<ReconciledRequirement>,
    pub discovery_attribution: Vec<DiscoveryAttribution>,
    pub evidence_synthesis: Vec<EvidenceSynthesis>,
    pub disagreements: Vec<String>,
    pub rejected_alternatives: Vec<RejectedAlternative>,
    pub implementation_risks: Vec<String>,
    pub compatibility_concerns: Vec<String>,
    pub caveats: Vec<String>,
    #[serde(default)]
    pub technical_suggestions: Vec<TechnicalSuggestion>,
    #[serde(default)]
    pub blocking_issues: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_questions: Vec<OpenQuestion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answered_questions: Vec<AnsweredQuestion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_readiness: Option<BuildReadiness>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Adoption {
    pub reconciled: ArtifactRef,
    pub authorization_label: String,
    pub adopted_at_ms: u128,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImplementationStatus {
    Submitted,
    Partial,
    Blocked,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Implementation {
    pub adoption: ArtifactRef,
    pub reconciled: ArtifactRef,
    pub discovery_baseline_commit: String,
    pub discovery_baseline_tree: String,
    pub build_start_commit: String,
    pub build_start_tree: String,
    pub target_commit: String,
    pub target_tree: String,
    pub producer_declaration: String,
    pub status: ImplementationStatus,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoverageState {
    Pass,
    Fail,
    Unknown,
    NotApplicable,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Coverage {
    pub requirement_id: String,
    pub state: CoverageState,
    pub rationale: String,
    pub evidence: Vec<String>,
    pub correction: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AuditAssessment {
    pub reconciled: ArtifactRef,
    pub adoption: ArtifactRef,
    pub implementation: ArtifactRef,
    pub coverage: Vec<Coverage>,
    pub assessor_context: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AuditReport {
    #[serde(flatten)]
    pub assessment: AuditAssessment,
    pub verdict: Verdict,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Pass,
    ChangesRequired,
    Blocked,
}

pub fn digest_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(value)?
        .into_iter()
        .chain(*b"\n")
        .collect())
}
pub fn decode<T: for<'a> Deserialize<'a>>(bytes: &[u8]) -> Result<T> {
    reject_duplicate_json_keys(bytes)?;
    serde_json::from_slice(bytes).context("invalid JSON payload")
}
pub fn artifact_ref(envelope: &Envelope, manifest_bytes: &[u8]) -> ArtifactRef {
    ArtifactRef {
        kind: envelope.kind.clone(),
        artifact_id: envelope.artifact_id.clone(),
        digest: digest_bytes(manifest_bytes),
    }
}
pub fn safe_relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.split('/').any(|part| part.is_empty() || part == "..")
}

pub fn validate_envelope(envelope: &Envelope) -> Result<()> {
    ensure!(
        envelope.schema_version == SCHEMA_VERSION,
        "unsupported artifact schema version {}",
        envelope.schema_version
    );
    ensure!(
        !envelope.artifact_id.is_empty() && !envelope.run_id.is_empty(),
        "artifact and run identity are required"
    );
    let mut paths = HashSet::new();
    for payload in &envelope.payloads {
        ensure!(
            safe_relative_path(&payload.path),
            "unsafe payload path: {}",
            payload.path
        );
        ensure!(
            paths.insert(&payload.path),
            "duplicate payload path: {}",
            payload.path
        );
    }
    Ok(())
}
pub fn validate_evidence_node(node: &EvidenceNode) -> Result<()> {
    let prefix = match node.kind {
        EvidenceKind::Question => "Q-",
        EvidenceKind::Finding => "F-",
        EvidenceKind::Decision => "D-",
        EvidenceKind::Requirement => "R-",
    };
    ensure!(
        node.id.starts_with(prefix)
            && node.id.len() > prefix.len()
            && node
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')),
        "invalid evidence node id {}",
        node.id
    );
    let valid = matches!(
        (&node.kind, &node.status),
        (
            EvidenceKind::Question,
            EvidenceStatus::Open
                | EvidenceStatus::Answered
                | EvidenceStatus::NoChange
                | EvidenceStatus::Blocked
        ) | (
            EvidenceKind::Finding,
            EvidenceStatus::Accepted | EvidenceStatus::Rejected | EvidenceStatus::Invalidated
        ) | (
            EvidenceKind::Decision | EvidenceKind::Requirement,
            EvidenceStatus::Accepted | EvidenceStatus::Rejected
        )
    );
    ensure!(valid, "invalid status for evidence node {}", node.id);
    ensure!(
        matches!(node.kind, EvidenceKind::Finding) == node.verification.is_some(),
        "finding {} needs a verification classification and non-findings must not declare one",
        node.id
    );
    ensure!(
        !node.required || matches!(node.kind, EvidenceKind::Question),
        "only questions may be required"
    );
    ensure!(
        !node.mandatory || matches!(node.kind, EvidenceKind::Requirement),
        "only requirements may be mandatory"
    );
    Ok(())
}
pub fn validate_requirement(requirement: &Requirement) -> Result<()> {
    ensure!(
        !requirement.id.trim().is_empty()
            && !requirement.text.trim().is_empty()
            && !requirement.acceptance.trim().is_empty(),
        "requirements need id, text, and acceptance criteria"
    );
    Ok(())
}
pub fn validate_reconciled_discovery(reconciled: &ReconciledDiscovery) -> Result<()> {
    let readiness = reconciled.readiness();
    ensure!(
        readiness
            .recommended_next_steps
            .iter()
            .any(|step| !step.trim().is_empty())
            && readiness
                .reasons
                .iter()
                .all(|reason| !reason.trim().is_empty()),
        "build readiness needs substantive reasons and recommended next steps"
    );
    ensure!(
        readiness.status != BuildReadinessStatus::Ready
            || (!reconciled.requirements.is_empty()
                && reconciled.blocking_issues.is_empty()
                && reconciled
                    .open_questions
                    .iter()
                    .all(|q| q.priority != QuestionPriority::RequiredForBuild)),
        "READY advice requires binding requirements and no unresolved issues or required questions"
    );
    ensure!(
        readiness.status != BuildReadinessStatus::NotReady || !readiness.reasons.is_empty(),
        "NOT_READY advice needs a reason"
    );
    ensure!(
        !reconciled.reconciled_id.is_empty()
            && !reconciled.goal.trim().is_empty()
            && !reconciled.core_result.trim().is_empty()
            && !reconciled.problem.trim().is_empty(),
        "reconciled Discovery needs identity, goal, problem, and a core result"
    );
    ensure!(
        !reconciled.discovery_attribution.is_empty(),
        "reconciled Discovery needs an attributed Discovery source"
    );
    ensure!(
        !reconciled.evidence_synthesis.is_empty(),
        "reconciled Discovery needs evidence synthesis"
    );
    let mut ids = HashSet::new();
    for item in &reconciled.requirements {
        validate_requirement(&item.requirement)?;
        ensure!(
            ids.insert(&item.requirement.id),
            "duplicate reconciled requirement id {}",
            item.requirement.id
        );
        match (&item.user_clarification, item.frozen_user_constraint) {
            (None, false) => ensure!(
                !item.requirement.governing && !item.source_refs.is_empty(),
                "Discovery-derived requirement {} needs Discovery authority and cannot be governing",
                item.requirement.id
            ),
            (Some(clarification), false) => ensure!(
                item.requirement.governing
                    && !clarification.trim().is_empty()
                    && item.source_refs.is_empty(),
                "user-clarification requirement {} needs explicit governing authority",
                item.requirement.id
            ),
            (None, true) => ensure!(
                item.requirement.governing && item.source_refs.is_empty(),
                "frozen user constraint {} needs governing authority",
                item.requirement.id
            ),
            (Some(_), true) => bail!(
                "requirement {} cannot be both a user clarification and frozen user constraint",
                item.requirement.id
            ),
        }
    }
    let mut suggestion_ids = HashSet::new();
    for suggestion in &reconciled.technical_suggestions {
        ensure!(
            !suggestion.id.trim().is_empty() && !suggestion.text.trim().is_empty(),
            "technical suggestions need an id and text"
        );
        ensure!(
            suggestion_ids.insert(&suggestion.id),
            "duplicate technical suggestion id {}",
            suggestion.id
        );
    }
    let mut synthesis_ids = HashSet::new();
    for item in &reconciled.evidence_synthesis {
        ensure!(
            !item.id.trim().is_empty()
                && !item.conclusion.trim().is_empty()
                && !item.evidence_summary.trim().is_empty()
                && !item.source_refs.is_empty(),
            "evidence synthesis entries need identity, conclusion, evidence summary, and sources"
        );
        ensure!(
            synthesis_ids.insert(&item.id),
            "duplicate evidence synthesis id {}",
            item.id
        );
    }
    for alternative in &reconciled.rejected_alternatives {
        ensure!(
            !alternative.direction.trim().is_empty() && !alternative.reason.trim().is_empty(),
            "rejected alternatives need a direction and reason"
        );
    }
    let mut question_ids = HashSet::new();
    for open in &reconciled.open_questions {
        ensure!(
            !open.id.trim().is_empty()
                && !open.question.trim().is_empty()
                && !open.why_it_matters.trim().is_empty()
                && !open.who_can_answer.trim().is_empty(),
            "open questions need an id, the question, why it matters, and who can answer it"
        );
        ensure!(
            question_ids.insert(&open.id),
            "duplicate open question id {}",
            open.id
        );
        let has_default = open
            .default_assumption
            .as_deref()
            .is_some_and(|default| !default.trim().is_empty());
        match open.priority {
            QuestionPriority::ImprovesBuild => ensure!(
                has_default,
                "open question {} improves Build, so it needs the default Build will assume",
                open.id
            ),
            QuestionPriority::RequiredForBuild => ensure!(
                open.default_assumption.is_none(),
                "open question {} has a default, so it only improves Build; mark it IMPROVES_BUILD",
                open.id
            ),
        }
    }
    let mut answer_ids = HashSet::new();
    for answered in &reconciled.answered_questions {
        ensure!(
            !answered.id.trim().is_empty()
                && !answered.question.trim().is_empty()
                && !answered.user_answer.trim().is_empty(),
            "answered questions need an id, the question, and the user's exact answer"
        );
        ensure!(
            answered.source_ref.as_ref().is_none_or(|source| source
                .node_id
                .as_deref()
                .is_some_and(|node| !node.trim().is_empty())),
            "answered question {} must cite the Discovery Question node it answers",
            answered.id
        );
        ensure!(
            answer_ids.insert(&answered.id),
            "duplicate answered question id {}",
            answered.id
        );
    }
    Ok(())
}
pub fn derive_verdict(
    reconciled: &ReconciledDiscovery,
    assessment: &AuditAssessment,
    implementation_status: &ImplementationStatus,
) -> Result<Verdict> {
    let required: HashSet<_> = reconciled
        .requirements
        .iter()
        .map(|item| item.requirement.id.as_str())
        .collect();
    let mut covered = HashSet::new();
    let mut blocked = false;
    let mut failed = false;
    for row in &assessment.coverage {
        ensure!(
            required.contains(row.requirement_id.as_str())
                && covered.insert(row.requirement_id.as_str()),
            "audit coverage has unknown or duplicate requirement {}",
            row.requirement_id
        );
        match row.state {
            CoverageState::Pass => ensure!(
                row.evidence
                    .iter()
                    .any(|reference| !reference.trim().is_empty()),
                "pass coverage needs at least one evidence reference"
            ),
            CoverageState::Fail => {
                ensure!(
                    row.evidence
                        .iter()
                        .any(|reference| !reference.trim().is_empty()),
                    "fail coverage needs at least one evidence reference"
                );
                ensure!(
                    !row.correction.trim().is_empty(),
                    "fail coverage needs a correction"
                );
                failed = true;
            }
            CoverageState::Unknown => blocked = true,
            CoverageState::NotApplicable => {
                ensure!(
                    !row.rationale.trim().is_empty(),
                    "not-applicable coverage needs a justification"
                );
                ensure!(
                    row.evidence
                        .iter()
                        .any(|reference| !reference.trim().is_empty()),
                    "not-applicable coverage needs evidence that the requirement condition is false"
                );
                let requirement = reconciled
                    .requirements
                    .iter()
                    .find(|item| item.requirement.id == row.requirement_id)
                    .expect("coverage requirement was validated above");
                ensure!(
                    requirement
                        .requirement
                        .condition
                        .as_deref()
                        .is_some_and(|condition| !condition.trim().is_empty()),
                    "not-applicable coverage is only valid for conditional requirement {}",
                    row.requirement_id
                );
            }
        }
    }
    if covered.len() != required.len() {
        blocked = true;
    }
    if failed {
        Ok(Verdict::ChangesRequired)
    } else if blocked || !matches!(implementation_status, ImplementationStatus::Submitted) {
        Ok(Verdict::Blocked)
    } else {
        Ok(Verdict::Pass)
    }
}

fn reject_duplicate_json_keys(bytes: &[u8]) -> Result<()> {
    struct Check;
    impl<'de> Deserialize<'de> for Check {
        fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
            d.deserialize_any(CheckVisitor)
        }
    }
    struct CheckVisitor;
    impl<'de> Visitor<'de> for CheckVisitor {
        type Value = Check;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("JSON without duplicate keys")
        }
        fn visit_bool<E: serde::de::Error>(self, _: bool) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_i64<E: serde::de::Error>(self, _: i64) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_u64<E: serde::de::Error>(self, _: u64) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_f64<E: serde::de::Error>(self, _: f64) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_str<E: serde::de::Error>(self, _: &str) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_string<E: serde::de::Error>(self, _: String) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_none<E: serde::de::Error>(self) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_unit<E: serde::de::Error>(self) -> std::result::Result<Check, E> {
            Ok(Check)
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut s: A,
        ) -> std::result::Result<Check, A::Error> {
            while s.next_element::<Check>()?.is_some() {}
            Ok(Check)
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Check, A::Error> {
            let mut keys = HashSet::new();
            while let Some(key) = map.next_key::<String>()? {
                if !keys.insert(key.clone()) {
                    return Err(serde::de::Error::custom(format!(
                        "duplicate JSON key: {key}"
                    )));
                }
                let _: Check = map.next_value()?;
            }
            Ok(Check)
        }
    }
    let mut d = serde_json::Deserializer::from_slice(bytes);
    Check::deserialize(&mut d).context("invalid JSON or duplicate object key")?;
    d.end().context("trailing JSON content")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_readiness_is_derived_without_rewriting_documents() {
        let ready = reconciled();
        let bytes = encode(&ready).unwrap();
        assert!(
            !String::from_utf8(bytes.clone())
                .unwrap()
                .contains("build_readiness")
        );
        assert_eq!(
            ready.readiness_for_outcome("IMPLEMENTATION_READY").status,
            BuildReadinessStatus::Ready
        );
        assert_eq!(
            ready.readiness_for_outcome("BLOCKED").status,
            BuildReadinessStatus::NotReady
        );
        assert_eq!(encode(&ready).unwrap(), bytes);
    }

    #[test]
    fn missing_requirements_yield_negative_advice_without_invalidating_synthesis() {
        let mut contract = reconciled();
        contract.requirements.clear();
        assert_eq!(contract.readiness().status, BuildReadinessStatus::NotReady);
        assert!(validate_reconciled_discovery(&contract).is_ok());
        contract.build_readiness = Some(BuildReadiness {
            status: BuildReadinessStatus::Ready,
            reasons: vec![],
            recommended_next_steps: vec!["Build".into()],
        });
        assert!(validate_reconciled_discovery(&contract).is_err());
    }

    #[test]
    fn answered_questions_need_a_cited_question_and_the_exact_answer() {
        let answered = AnsweredQuestion {
            id: "A-1".into(),
            source_ref: Some(DiscoverySourceRef {
                discovery_artifact_id: "discovery".into(),
                node_id: Some("Q-1".into()),
            }),
            question: "Which status code does the vendor return?".into(),
            user_answer: "It returns 404 for missing records.".into(),
        };
        let mut contract = reconciled();
        contract.answered_questions = vec![answered.clone()];
        assert!(validate_reconciled_discovery(&contract).is_ok());
        assert!(
            String::from_utf8(encode(&contract).unwrap())
                .unwrap()
                .contains("answered_questions")
        );

        let mut artifact_only = answered.clone();
        artifact_only.source_ref.as_mut().unwrap().node_id = None;
        contract.answered_questions = vec![artifact_only];
        assert!(validate_reconciled_discovery(&contract).is_err());

        let mut from_earlier_reconcile = answered.clone();
        from_earlier_reconcile.source_ref = None;
        contract.answered_questions = vec![from_earlier_reconcile];
        assert!(validate_reconciled_discovery(&contract).is_ok());

        let mut unanswered = answered.clone();
        unanswered.user_answer = " ".into();
        contract.answered_questions = vec![unanswered];
        assert!(validate_reconciled_discovery(&contract).is_err());

        contract.answered_questions = vec![answered.clone(), answered];
        assert!(validate_reconciled_discovery(&contract).is_err());
    }

    fn open_question(id: &str, priority: QuestionPriority, default: Option<&str>) -> OpenQuestion {
        OpenQuestion {
            id: id.into(),
            priority,
            question: format!("Plain-language question {id}?"),
            why_it_matters: "It changes which records Build must handle.".into(),
            who_can_answer: "The ticket author".into(),
            default_assumption: default.map(Into::into),
            source_refs: vec![],
        }
    }

    #[test]
    fn readiness_says_which_answers_unlock_and_which_improve_build() {
        let questions = [
            open_question("OQ-1", QuestionPriority::RequiredForBuild, None),
            open_question("OQ-2", QuestionPriority::RequiredForBuild, None),
            open_question(
                "OQ-3",
                QuestionPriority::ImprovesBuild,
                Some("Keep today's order."),
            ),
        ];
        let advice = BuildReadiness::assess(&questions, &[], true);
        assert_eq!(advice.status, BuildReadinessStatus::NotReady);
        assert_eq!(
            advice.recommended_next_steps[..2],
            [
                "Once you answer OQ-1 and OQ-2, this can go to Build.".to_owned(),
                "If you also answer OQ-3, the Build will be better; otherwise it assumes the stated defaults.".to_owned(),
            ]
        );
        assert_eq!(advice.reasons.len(), 2);

        let advice = BuildReadiness::assess(&questions[2..], &[], true);
        assert_eq!(advice.status, BuildReadinessStatus::Ready);
        assert_eq!(
            advice.recommended_next_steps[0],
            "If you answer OQ-3, the Build will be better; otherwise it assumes the stated defaults."
        );

        let three = [
            open_question("OQ-1", QuestionPriority::RequiredForBuild, None),
            open_question("OQ-2", QuestionPriority::RequiredForBuild, None),
            open_question("OQ-4", QuestionPriority::RequiredForBuild, None),
        ];
        assert_eq!(
            BuildReadiness::assess(&three, &[], true).recommended_next_steps[0],
            "Once you answer OQ-1, OQ-2, and OQ-4, this can go to Build."
        );
    }

    #[test]
    fn open_questions_rank_by_whether_a_responsible_default_exists() {
        let mut contract = reconciled();
        contract.open_questions = vec![
            open_question("OQ-1", QuestionPriority::RequiredForBuild, None),
            open_question(
                "OQ-2",
                QuestionPriority::ImprovesBuild,
                Some("Keep today's order."),
            ),
        ];
        contract.build_readiness =
            Some(BuildReadiness::assess(&contract.open_questions, &[], true));
        assert!(validate_reconciled_discovery(&contract).is_ok());

        contract.open_questions[1].default_assumption = None;
        assert!(validate_reconciled_discovery(&contract).is_err());

        contract.open_questions[1].default_assumption = Some("Keep today's order.".into());
        contract.open_questions[0].default_assumption = Some("Guess".into());
        assert!(validate_reconciled_discovery(&contract).is_err());

        contract.open_questions[0].default_assumption = None;
        contract.open_questions[0].who_can_answer = " ".into();
        assert!(validate_reconciled_discovery(&contract).is_err());

        contract.open_questions[0].who_can_answer = "The ticket author".into();
        contract.build_readiness = Some(BuildReadiness::assess(&[], &[], true));
        assert!(validate_reconciled_discovery(&contract).is_err());
    }

    #[test]
    fn negative_advice_never_sends_the_user_back_to_fresh_discovery() {
        for has_requirements in [true, false] {
            let advice = BuildReadiness::from_issues(
                &["Vendor behavior is unknown.".into()],
                has_requirements,
            );
            let steps = advice.recommended_next_steps.join(" ");
            assert!(steps.contains("no fresh Discovery runs are needed"));
            assert_eq!(steps.contains("request Build now"), has_requirements);
        }
    }

    fn reconciled() -> ReconciledDiscovery {
        ReconciledDiscovery {
            reconciled_id: "reconciled".into(),
            context_id: "context".into(),
            baseline_commit: "baseline".into(),
            baseline_tree: "tree".into(),
            goal: "goal".into(),
            core_result: "result".into(),
            problem: "problem".into(),
            product_behavior_changed: vec!["behavior changes".into()],
            product_behavior_unchanged: vec![],
            technical_behavior_changed: vec!["implementation changes".into()],
            technical_behavior_unchanged: vec![],
            requirements: vec!["R-1", "R-2"]
                .into_iter()
                .map(|id| ReconciledRequirement {
                    requirement: Requirement {
                        id: id.into(),
                        text: "required behavior".into(),
                        acceptance: "proof".into(),
                        condition: None,
                        governing: false,
                    },
                    source_refs: vec![DiscoverySourceRef {
                        discovery_artifact_id: "discovery".into(),
                        node_id: None,
                    }],
                    user_clarification: None,
                    frozen_user_constraint: false,
                })
                .collect(),
            discovery_attribution: vec![DiscoveryAttribution {
                discovery_artifact_id: "discovery".into(),
                label: "fixture".into(),
                host: "test".into(),
                provider: None,
                model: None,
                model_effort: None,
            }],
            evidence_synthesis: vec![EvidenceSynthesis {
                id: "E-1".into(),
                conclusion: "Fixture evidence".into(),
                source_refs: vec![DiscoverySourceRef {
                    discovery_artifact_id: "discovery".into(),
                    node_id: None,
                }],
                verification_methods: vec![],
                evidence_summary: "Fixture synthesis".into(),
                limitations: "Test only".into(),
            }],
            disagreements: vec![],
            rejected_alternatives: vec![],
            implementation_risks: vec![],
            compatibility_concerns: vec![],
            caveats: vec![],
            technical_suggestions: vec![],
            blocking_issues: vec![],
            open_questions: vec![],
            answered_questions: vec![],
            build_readiness: None,
        }
    }

    fn assessment(coverage: Vec<Coverage>) -> AuditAssessment {
        let reference = |kind: ArtifactKind, id: &str| ArtifactRef {
            kind,
            artifact_id: id.into(),
            digest: "d".repeat(64),
        };
        AuditAssessment {
            reconciled: reference(ArtifactKind::ReconciledDiscovery, "reconciled"),
            adoption: reference(ArtifactKind::Adoption, "adoption"),
            implementation: reference(ArtifactKind::Implementation, "implementation"),
            coverage,
            assessor_context: "test".into(),
        }
    }

    fn row(id: &str, state: CoverageState) -> Coverage {
        Coverage {
            requirement_id: id.into(),
            state,
            rationale: "assessed".into(),
            evidence: vec!["test".into()],
            correction: String::new(),
        }
    }

    #[test]
    fn duplicate_keys_fail() {
        assert!(decode::<serde_json::Value>(br#"{\"x\":1,\"x\":2}"#).is_err());
    }

    #[test]
    fn legacy_resolved_question_status_is_rejected() {
        assert!(serde_json::from_str::<EvidenceStatus>("\"resolved\"").is_err());
        assert_eq!(
            serde_json::from_str::<EvidenceStatus>("\"answered\"").unwrap(),
            EvidenceStatus::Answered
        );
    }

    #[test]
    fn failed_requirement_cannot_pass() {
        let mut failed = row("R-1", CoverageState::Fail);
        failed.correction = "Fix the required behavior.".into();
        assert_eq!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![failed, row("R-2", CoverageState::Pass)]),
                &ImplementationStatus::Submitted,
            )
            .unwrap(),
            Verdict::ChangesRequired
        );
    }

    #[test]
    fn passed_coverage_needs_evidence() {
        let mut passed = row("R-1", CoverageState::Pass);
        passed.evidence = vec![" ".into()];
        assert!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![passed, row("R-2", CoverageState::Pass)]),
                &ImplementationStatus::Submitted,
            )
            .is_err()
        );
    }

    #[test]
    fn failed_coverage_needs_evidence() {
        let mut failed = row("R-1", CoverageState::Fail);
        failed.evidence = vec![];
        failed.correction = "Fix the requirement.".into();
        assert!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![failed, row("R-2", CoverageState::Pass)]),
                &ImplementationStatus::Submitted,
            )
            .is_err()
        );
    }

    #[test]
    fn failed_coverage_needs_a_correction() {
        let failed = row("R-1", CoverageState::Fail);
        assert!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![failed, row("R-2", CoverageState::Pass)]),
                &ImplementationStatus::Submitted,
            )
            .is_err()
        );
    }

    #[test]
    fn unknown_requirement_cannot_pass() {
        assert_eq!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![
                    row("R-1", CoverageState::Unknown),
                    row("R-2", CoverageState::Pass)
                ]),
                &ImplementationStatus::Submitted,
            )
            .unwrap(),
            Verdict::Blocked
        );
    }

    #[test]
    fn missing_coverage_cannot_pass() {
        assert_eq!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![row("R-1", CoverageState::Pass)]),
                &ImplementationStatus::Submitted,
            )
            .unwrap(),
            Verdict::Blocked
        );
    }

    #[test]
    fn partial_implementation_cannot_pass() {
        assert_eq!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![
                    row("R-1", CoverageState::Pass),
                    row("R-2", CoverageState::Pass)
                ]),
                &ImplementationStatus::Partial,
            )
            .unwrap(),
            Verdict::Blocked
        );
    }

    #[test]
    fn unconditional_requirement_cannot_be_not_applicable() {
        let mut not_applicable = row("R-2", CoverageState::NotApplicable);
        not_applicable.rationale = "requirement does not apply to this target".into();
        assert!(
            derive_verdict(
                &reconciled(),
                &assessment(vec![row("R-1", CoverageState::Pass), not_applicable]),
                &ImplementationStatus::Submitted,
            )
            .is_err()
        );
    }

    #[test]
    fn not_applicable_coverage_needs_evidence() {
        let mut reconciled = reconciled();
        reconciled.requirements[1].requirement.condition =
            Some("When legacy mode is enabled.".into());
        let mut not_applicable = row("R-2", CoverageState::NotApplicable);
        not_applicable.rationale = "Legacy mode is disabled for this implementation.".into();
        not_applicable.evidence = vec![];
        assert!(
            derive_verdict(
                &reconciled,
                &assessment(vec![row("R-1", CoverageState::Pass), not_applicable]),
                &ImplementationStatus::Submitted,
            )
            .is_err()
        );
    }

    #[test]
    fn justified_not_applicable_conditional_requirement_can_pass() {
        let mut reconciled = reconciled();
        reconciled.requirements[1].requirement.condition =
            Some("When legacy mode is enabled.".into());
        let mut not_applicable = row("R-2", CoverageState::NotApplicable);
        not_applicable.rationale = "Legacy mode is disabled for this implementation.".into();
        assert_eq!(
            derive_verdict(
                &reconciled,
                &assessment(vec![row("R-1", CoverageState::Pass), not_applicable]),
                &ImplementationStatus::Submitted,
            )
            .unwrap(),
            Verdict::Pass
        );
    }
}

pub mod investigation;
