use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::ContractError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerModel {
    Sync,
    Event,
    Batch,
    Continuous,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdaptationHorizon {
    Stateless,
    Memory,
    SelfImproving,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub trigger: TriggerModel,
    pub adaptation: AdaptationHorizon,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilitySurface {
    Tools,
    Code,
    Retrieval,
    MemoryIo,
    Environment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CognitionKind {
    Linear,
    Reactive,
    PlanFirst,
    Reflective,
    Branching,
    Stochastic,
    Utility,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlLocus {
    Static,
    Mixed,
    ModelDirected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Topology {
    Hierarchical,
    Pipeline,
    HubSpoke,
    Peer,
    Graph,
    Blackboard,
    Swarm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoordinationConfig {
    pub cardinality: u32,
    pub topology: Option<Topology>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GovernancePoint {
    PreInput,
    InLoop,
    PostOutput,
    CrossCutting,
    Aggregation,
}

/// Complete AAWDS v0.2 tuple `S = <E, L1, L2, L3, L4, L5>` for a single agent instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AawdsProfile {
    pub schema_version: u32,
    pub agent_id: String,
    pub revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dna_version: Option<String>,
    pub envelope: Envelope,
    pub l1_capability_surface: Vec<CapabilitySurface>,
    pub l2_cognition: Option<CognitionKind>,
    pub l3_control_locus: ControlLocus,
    pub l4_coordination: CoordinationConfig,
    pub l5_governance: Vec<GovernancePoint>,
}

impl AawdsProfile {
    /// Enforce AAWDS v0.2 structural dependencies (L2 iff L3 != static; topology iff n > 1).
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema_version != 1 {
            return Err(ContractError::UnsupportedSchemaVersion(self.schema_version));
        }
        if self.agent_id.trim().is_empty() {
            return Err(ContractError::AawdsInvariant("agent_id cannot be empty".into()));
        }
        if self.l1_capability_surface.is_empty() {
            return Err(ContractError::AawdsInvariant(
                "l1_capability_surface must be non-empty".into(),
            ));
        }
        let l1_unique: HashSet<_> = self.l1_capability_surface.iter().collect();
        if l1_unique.len() != self.l1_capability_surface.len() {
            return Err(ContractError::AawdsInvariant(
                "l1_capability_surface contains duplicate entries".into(),
            ));
        }
        match (&self.l3_control_locus, &self.l2_cognition) {
            (ControlLocus::Static, Some(_)) => {
                return Err(ContractError::AawdsInvariant(
                    "L2 cognition must be null when L3 control locus is static".into(),
                ));
            }
            (ControlLocus::Mixed | ControlLocus::ModelDirected, None) => {
                return Err(ContractError::AawdsInvariant(
                    "L2 cognition must be specified when L3 control locus is not static".into(),
                ));
            }
            _ => {}
        }
        if self.l4_coordination.cardinality == 0 {
            return Err(ContractError::AawdsInvariant(
                "L4 cardinality must be >= 1".into(),
            ));
        }
        if self.l4_coordination.cardinality == 1 && self.l4_coordination.topology.is_some() {
            return Err(ContractError::AawdsInvariant(
                "L4 topology must be null when cardinality is 1".into(),
            ));
        }
        if self.l4_coordination.cardinality > 1 && self.l4_coordination.topology.is_none() {
            return Err(ContractError::AawdsInvariant(
                "L4 topology must be specified when cardinality > 1".into(),
            ));
        }
        Ok(())
    }
}
