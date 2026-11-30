//! Core domain types, AAWDS v0.2 invariants, DNA verification, and IPC contracts.

pub mod architecture;
pub mod capability;
pub mod dna;
pub mod evaluation;
pub mod interface;
pub mod ipc;
pub mod lineage;
pub mod task;

use thiserror::Error;

/// Shared contract validation errors across Strategy, Execution, and UI boundaries.
#[derive(Debug, Error)]
pub enum ContractError {
    #[error("unsupported schema version: {0}")]
    UnsupportedSchemaVersion(u32),
    #[error("AAWDS invariant violation: {0}")]
    AawdsInvariant(String),
    #[error("lineage invariant violation: {0}")]
    LineageInvariant(String),
    #[error("interface validation violation: {0}")]
    InterfaceViolation(String),
    #[error("DNA integrity check failed for {file}: {reason}")]
    DnaIntegrity { file: String, reason: String },
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}
