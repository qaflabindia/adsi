use crate::envelope::persistence::InstanceStore;
use dsi_core::architecture::{
    AdaptationHorizon, AawdsProfile, CapabilitySurface, CognitionKind, ControlLocus,
    CoordinationConfig, Envelope, GovernancePoint, TriggerModel,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryInstance {
    pub agent_id: String,
    pub parent_agent_id: Option<String>,
    pub generation_depth: u32,
    pub max_depth: u32,
    pub can_propagate: bool,
    pub lineage_budget_usd: f64,
    pub spent_budget_usd: f64,
    pub dna_version: String,
    pub status: String,
    pub created_at_ms: i64,
}

pub fn load_registry_instance(data_dir: &Path, agent_id: &str) -> Result<Option<RegistryInstance>, String> {
    let conn = Connection::open(data_dir.join("registry/registry.sqlite"))
        .map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT agent_id, parent_agent_id, generation_depth, max_depth, can_propagate,
                    lineage_budget_usd, spent_budget_usd, dna_version, status, created_at_ms
             FROM instances WHERE agent_id = ?1",
        )
        .map_err(|e| e.to_string())?;
    let mut rows = stmt
        .query_map(params![agent_id], map_reg_row)
        .map_err(|e| e.to_string())?;
    rows.next().transpose().map_err(|e| e.to_string())
}

pub fn list_registry_instances(data_dir: &Path) -> Result<Vec<RegistryInstance>, String> {
    let conn = Connection::open(data_dir.join("registry/registry.sqlite"))
        .map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT agent_id, parent_agent_id, generation_depth, max_depth, can_propagate,
                    lineage_budget_usd, spent_budget_usd, dna_version, status, created_at_ms
             FROM instances ORDER BY generation_depth ASC, created_at_ms ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], map_reg_row)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

pub fn init_descendant_storage(
    data_dir: &Path,
    child_id: &str,
    dna_version: &str,
    now_ms: i64,
) -> Result<InstanceStore, String> {
    let inst_dir = data_dir.join("instances").join(child_id);
    std::fs::create_dir_all(inst_dir.join("workspace")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(inst_dir.join("artefacts")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(inst_dir.join("interfaces")).map_err(|e| e.to_string())?;

    let profile = AawdsProfile {
        schema_version: 1,
        agent_id: child_id.to_string(),
        revision: 0,
        dna_version: Some(dna_version.to_string()),
        envelope: Envelope {
            trigger: TriggerModel::Sync,
            adaptation: AdaptationHorizon::Memory,
        },
        l1_capability_surface: vec![
            CapabilitySurface::Tools,
            CapabilitySurface::Retrieval,
            CapabilitySurface::MemoryIo,
            CapabilitySurface::Environment,
        ],
        l2_cognition: Some(CognitionKind::Reactive),
        l3_control_locus: ControlLocus::Mixed,
        l4_coordination: CoordinationConfig {
            cardinality: 1,
            topology: None,
        },
        l5_governance: vec![
            GovernancePoint::PreInput,
            GovernancePoint::InLoop,
            GovernancePoint::PostOutput,
            GovernancePoint::CrossCutting,
        ],
    };
    profile.validate().map_err(|e| e.to_string())?;
    std::fs::write(
        inst_dir.join("architecture.json"),
        serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let store = InstanceStore::open(&inst_dir.join("state.sqlite")).map_err(|e| e.to_string())?;
    store
        .ensure_conversation("conv-default", child_id, "Descendant Session", now_ms)
        .map_err(|e| e.to_string())?;
    Ok(store)
}

fn map_reg_row(r: &rusqlite::Row<'_>) -> Result<RegistryInstance, rusqlite::Error> {
    Ok(RegistryInstance {
        agent_id: r.get(0)?,
        parent_agent_id: r.get(1)?,
        generation_depth: r.get::<_, i64>(2)? as u32,
        max_depth: r.get::<_, i64>(3)? as u32,
        can_propagate: r.get::<_, i64>(4)? != 0,
        lineage_budget_usd: r.get(5)?,
        spent_budget_usd: r.get(6)?,
        dna_version: r.get(7)?,
        status: r.get(8)?,
        created_at_ms: r.get(9)?,
    })
}
