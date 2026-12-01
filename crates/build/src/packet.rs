use anyhow::{Context, Result, ensure};
use orchestrate_contracts::{Adoption, ArtifactKind, CoverageState, ReconciledDiscovery};
use orchestrate_core::{Effort, Store, provider::ResponseSchema, write_bytes_sync};
use serde_json::{Value, json};
use std::path::Path;

use crate::state::{
    BuildPlan, BuildState, Gate, Scope, current_action_dir, load_phase_documents, read_build_file,
    validate_feedback_path,
};

pub struct ActionPacket {
    pub action_dir: std::path::PathBuf,
    pub prompt: String,
    /// The gate's final-answer schema, handed to the provider adapter.
    pub response_schema: ResponseSchema,
}

/// JSON Schema for one gate action's final answer. Provider adapters ask their
/// provider for it natively; the controller still validates every answer
/// itself. Objects are closed and every property is required, with optional
/// fields nullable, so the schema also fits strict structured-output modes.
pub fn gate_response_schema(gate: &Gate, action_id: &str) -> Value {
    let action_id = json!({"type": "string", "enum": [action_id]});
    let outcome = |outcomes: &[&str]| json!({"type": "string", "enum": outcomes});
    let report = json!({
        "type": "string",
        "description": "Non-empty report, concise but complete enough to guide the next role."
    });
    match gate {
        Gate::Work => closed_object(json!({
            "action_id": action_id,
            "outcome": outcome(&["complete", "blocked"]),
            "report": report,
            "commit": {
                "type": ["string", "null"],
                "description": "Full SHA of the new commit when outcome is complete; null when blocked."
            }
        })),
        Gate::Review => closed_object(json!({
            "action_id": action_id,
            "outcome": outcome(&["pass", "changes_required", "blocked"]),
            "report": report,
            "inspected_commit": {
                "type": "string",
                "description": "Full SHA of the exact checkpoint commit inspected."
            }
        })),
        Gate::Audit => {
            let artifact_ref = closed_object(json!({
                "kind": {
                    "type": "string",
                    "enum": [
                        ArtifactKind::Discovery,
                        ArtifactKind::ReconciledDiscovery,
                        ArtifactKind::Adoption,
                        ArtifactKind::Implementation,
                        ArtifactKind::Audit
                    ]
                },
                "artifact_id": {"type": "string"},
                "digest": {"type": "string"}
            }));
            let coverage = closed_object(json!({
                "requirement_id": {"type": "string"},
                "state": {
                    "type": "string",
                    "enum": [
                        CoverageState::Pass,
                        CoverageState::Fail,
                        CoverageState::Unknown,
                        CoverageState::NotApplicable
                    ]
                },
                "rationale": {"type": "string"},
                "evidence": {"type": "array", "items": {"type": "string"}},
                "correction": {"type": "string"}
            }));
            let assessment = closed_object(json!({
                "reconciled": artifact_ref,
                "adoption": artifact_ref,
                "implementation": artifact_ref,
                "coverage": {"type": "array", "items": coverage},
                "assessor_context": {"type": "string"}
            }));
            closed_object(json!({
                "action_id": action_id,
                "outcome": outcome(&["complete", "blocked"]),
                "report": report,
                "assessment": {"anyOf": [assessment, {"type": "null"}]}
            }))
        }
        Gate::Unblock => closed_object(json!({
            "action_id": action_id,
            "outcome": outcome(&["retry", "blocked"]),
            "report": report
        })),
    }
}

fn closed_object(properties: Value) -> Value {
    let required: Vec<String> = properties
        .as_object()
        .map(|properties| properties.keys().cloned().collect())
        .unwrap_or_default();
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties
    })
}

pub fn create_action_packet(
    store: &Store,
    effort: &Effort,
    build_dir: &Path,
    plan: &BuildPlan,
    state: &BuildState,
    action_id: &str,
) -> Result<ActionPacket> {
    let action_dir = current_action_dir(build_dir, action_id)?;
    let source_checkout = (state.gate != Gate::Work).then(|| action_dir.join("checkout"));
    let (_, reconciled): (_, ReconciledDiscovery) =
        store.load_json(effort, &state.reconciled, "reconciled-discovery.json")?;
    let (_, adoption): (_, Adoption) = store.load_json(effort, &state.adoption, "adoption.json")?;
    ensure!(
        adoption.reconciled == state.reconciled,
        "Build Adoption does not match the state Reconciled Discovery"
    );
    let phase = match &state.scope {
        Scope::Phase { index } => {
            let id = plan
                .phases
                .get(*index)
                .context("Build scope refers to a missing phase")?;
            Some(
                json!({"index": index, "id": id, "documents": load_phase_documents(build_dir, id)?}),
            )
        }
        Scope::Final => None,
    };
    let mut feedback = Vec::new();
    for item in &state.feedback {
        validate_feedback_path(&item.path)?;
        let content = String::from_utf8(read_build_file(build_dir, &item.path)?)
            .with_context(|| format!("feedback {} is not UTF-8", item.path))?;
        feedback.push(json!({"purpose": item.purpose, "path": item.path, "report": content}));
    }
    let guide = match state.gate {
        Gate::Work => orchestrate_guides::WORK,
        Gate::Review => orchestrate_guides::REVIEW,
        Gate::Audit => orchestrate_guides::FINAL_AUDIT,
        Gate::Unblock => orchestrate_guides::UNBLOCK,
    };
    let packet = json!({
        "schema_version": 2,
        "action_id": action_id,
        "gate": state.gate,
        "scope": state.scope,
        "checkpoint_commit": state.checkpoint_commit,
        "build_start_commit": state.build_start_commit,
        "reconciled": state.reconciled,
        "binding_reconciled": reconciled,
        "adoption": state.adoption,
        "phase": phase,
        "feedback": feedback,
        "unblock_context": state.unblock,
        "source_checkout": source_checkout,
        "implementation": state.implementation,
        "audit_contract": "Return an assessment object with exact reconciled, adoption, and implementation ArtifactRefs; coverage must address every binding requirement."
    });
    write_bytes_sync(
        &action_dir.join("action.json"),
        &orchestrate_contracts::encode(&packet)?,
    )?;
    let packet_text = serde_json::to_string_pretty(&packet)?;
    let output_shape = match state.gate {
        Gate::Work => format!(
            r#"{{"action_id":"{action_id}","outcome":"complete|blocked","report":"non-empty","commit":"required only when complete"}}"#
        ),
        Gate::Review => format!(
            r#"{{"action_id":"{action_id}","outcome":"pass|changes_required|blocked","report":"non-empty","inspected_commit":"required"}}"#
        ),
        Gate::Audit => format!(
            r#"{{"action_id":"{action_id}","outcome":"complete|blocked","report":"non-empty","assessment":"required only when complete"}}"#
        ),
        Gate::Unblock => format!(
            r#"{{"action_id":"{action_id}","outcome":"retry|blocked","report":"non-empty"}}"#
        ),
    };
    let prompt = format!(
        "You are the {role} role in Orchestrate Build.\n\n{guide}\n\nThe authoritative action packet follows. Do not modify or create controller-owned evidence files. Perform only the assigned gate. Return exactly one JSON object and no surrounding prose or code fence. Required shape: {shape}\n\nGate: {gate:?}; action_id: {action_id}. The response action_id must match exactly. The report must be concise but complete enough to guide the next role.\n\nACTION PACKET:\n{packet_text}\n",
        role = match state.gate {
            Gate::Work => "Worker",
            Gate::Review => "Reviewer",
            Gate::Audit => "Audit",
            Gate::Unblock => "Unblock",
        },
        guide = guide.trim(),
        shape = output_shape,
        gate = state.gate,
        packet_text = packet_text,
    );
    write_bytes_sync(&action_dir.join("prompt.md"), prompt.as_bytes())?;
    let response_schema = ResponseSchema {
        schema: gate_response_schema(&state.gate, action_id),
        dir: action_dir.clone(),
    };
    Ok(ActionPacket {
        action_dir,
        prompt,
        response_schema,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strict structured-output modes (Codex) need every object closed with
    /// every property required.
    fn assert_strict(schema: &Value, path: &str) {
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            assert_eq!(schema["type"], "object", "{path}");
            assert_eq!(schema["additionalProperties"], false, "{path}");
            let mut required: Vec<_> = schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .map(|name| name.as_str().unwrap())
                .collect();
            required.sort_unstable();
            let mut names: Vec<_> = properties.keys().map(String::as_str).collect();
            names.sort_unstable();
            assert_eq!(required, names, "{path}");
            for (name, property) in properties {
                assert_strict(property, &format!("{path}.{name}"));
            }
        }
        if let Some(items) = schema.get("items") {
            assert_strict(items, &format!("{path}[]"));
        }
        for variant in schema
            .get("anyOf")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            assert_strict(variant, &format!("{path}|"));
        }
    }

    #[test]
    fn gate_response_schemas_pin_the_action_and_require_every_field() {
        for (gate, outcomes, field) in [
            (Gate::Work, &["complete", "blocked"][..], "commit"),
            (
                Gate::Review,
                &["pass", "changes_required", "blocked"][..],
                "inspected_commit",
            ),
            (Gate::Audit, &["complete", "blocked"][..], "assessment"),
            (Gate::Unblock, &["retry", "blocked"][..], "report"),
        ] {
            let schema = gate_response_schema(&gate, "a-123");
            assert_strict(&schema, &format!("{gate:?}"));
            let properties = &schema["properties"];
            assert_eq!(properties["action_id"]["enum"], json!(["a-123"]));
            assert_eq!(properties["outcome"]["enum"], json!(outcomes));
            assert_eq!(properties["report"]["type"], "string");
            assert!(
                schema["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(field))
            );
        }
        // The field missing in the 2026-11-13 stops is a required, non-null string.
        let review = gate_response_schema(&Gate::Review, "a-123");
        assert_eq!(review["properties"]["inspected_commit"]["type"], "string");
        // Fields the controller accepts as absent are nullable instead.
        let work = gate_response_schema(&Gate::Work, "a-123");
        assert_eq!(
            work["properties"]["commit"]["type"],
            json!(["string", "null"])
        );
        let audit = gate_response_schema(&Gate::Audit, "a-123");
        let variants = audit["properties"]["assessment"]["anyOf"]
            .as_array()
            .unwrap();
        assert!(variants.contains(&json!({"type": "null"})));
        let assessment = &variants[0]["properties"];
        assert_eq!(
            assessment["coverage"]["items"]["properties"]["state"]["enum"],
            json!(["pass", "fail", "unknown", "not_applicable"])
        );
        assert_eq!(
            assessment["reconciled"]["properties"]["kind"]["enum"],
            json!([
                "discovery",
                "reconciled_discovery",
                "adoption",
                "implementation",
                "audit"
            ])
        );
    }
}
