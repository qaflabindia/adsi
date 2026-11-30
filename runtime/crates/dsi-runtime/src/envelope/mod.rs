pub mod backup;
pub mod continuity_store;
pub mod interfaces;
pub mod persistence;
pub mod scheduler;
pub mod task_store;

use dsi_core::architecture::{
    AdaptationHorizon, AawdsProfile, CapabilitySurface, CognitionKind, ControlLocus,
    CoordinationConfig, Envelope, GovernancePoint, TriggerModel,
};
use dsi_core::dna::{load_and_verify_dna, VerifiedDnaBundle};
use dsi_core::task::BrainReadiness;
use dsi_core::ContractError;
use persistence::{init_registry, InstanceStore};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub agent_id: String,
    pub dna_version: String,
    pub dna_files_verified: usize,
    pub brain_readiness: BrainReadiness,
    pub transmutation_unlocked: bool,
    pub transfiguration_unlocked: bool,
    pub executable_skills_enabled: bool,
    pub data_dir: PathBuf,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Germinate the seed runtime by verifying `.md` DNA integrity, initializing SQLite, and checking brain readiness.
pub fn germinate(
    spec_dir: &Path,
    data_dir: &Path,
    has_verified_llm_key: bool,
) -> Result<(RuntimeStatus, VerifiedDnaBundle, AawdsProfile), ContractError> {
    germinate_for_agent(spec_dir, data_dir, "agent-root-01", has_verified_llm_key)
}

pub fn germinate_for_agent(
    spec_dir: &Path,
    data_dir: &Path,
    agent_id_in: &str,
    has_verified_llm_key: bool,
) -> Result<(RuntimeStatus, VerifiedDnaBundle, AawdsProfile), ContractError> {
    let dna = load_and_verify_dna(spec_dir)?;
    let agent_id = agent_id_in.to_string();

    let profile = AawdsProfile {
        schema_version: 1,
        agent_id: agent_id.clone(),
        revision: 0,
        dna_version: Some(dna.manifest.dna_version.clone()),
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
    profile.validate()?;

    let instance_dir = data_dir.join("instances").join(&agent_id);
    std::fs::create_dir_all(instance_dir.join("workspace"))?;
    std::fs::create_dir_all(instance_dir.join("artefacts"))?;
    std::fs::create_dir_all(instance_dir.join("interfaces"))?;
    std::fs::write(
        instance_dir.join("architecture.json"),
        serde_json::to_string_pretty(&profile)?,
    )?;

    let ts = now_ms();
    let _ = init_registry(
        &data_dir.join("registry/registry.sqlite"),
        &agent_id,
        &dna.manifest.dna_version,
        ts,
    );
    if let Ok(store) = InstanceStore::open(&instance_dir.join("state.sqlite")) {
        let _ = store.ensure_conversation("conv-default", &agent_id, "Primary Session", ts);
    }

    let (brain_readiness, unlocked) = if has_verified_llm_key {
        (BrainReadiness::BrainAcquired, true)
    } else {
        (BrainReadiness::DormantNoBrain, false)
    };

    let status = RuntimeStatus {
        agent_id,
        dna_version: dna.manifest.dna_version.clone(),
        dna_files_verified: dna.documents.len(),
        brain_readiness,
        transmutation_unlocked: unlocked,
        transfiguration_unlocked: unlocked,
        executable_skills_enabled: false,
        data_dir: data_dir.to_path_buf(),
    };

    Ok((status, dna, profile))
}
