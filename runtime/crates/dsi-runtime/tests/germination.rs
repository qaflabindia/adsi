use dsi_core::task::BrainReadiness;
use dsi_runtime::envelope::germinate;
use dsi_runtime::governance::ensure_brain_acquired;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

#[test]
fn germination_keeps_md_dna_and_gates_brain_operations() {
    let spec_dir = repo_root().join("specifications");
    let data_dir = repo_root().join("agent-dsi-data");

    let (dormant, dna, profile) =
        germinate(&spec_dir, &data_dir, false).expect("dormant germination");
    assert_eq!(dormant.brain_readiness, BrainReadiness::DormantNoBrain);
    assert!(!dormant.transmutation_unlocked);
    assert!(!dormant.transfiguration_unlocked);
    assert!(!dormant.executable_skills_enabled);
    assert!(dna.documents.contains_key("GENESIS.md"));
    assert_eq!(profile.agent_id, "agent-root-01");

    assert!(ensure_brain_acquired(&dormant.brain_readiness, "transmutation").is_err());
    assert!(ensure_brain_acquired(&dormant.brain_readiness, "transfiguration").is_err());

    let (ready, _, _) = germinate(&spec_dir, &data_dir, true).expect("brain-acquired germination");
    assert_eq!(ready.brain_readiness, BrainReadiness::BrainAcquired);
    assert!(ready.transmutation_unlocked);
    assert!(ready.transfiguration_unlocked);
    assert!(ensure_brain_acquired(&ready.brain_readiness, "transmutation").is_ok());
    assert!(ensure_brain_acquired(&ready.brain_readiness, "transfiguration").is_ok());
}
