use dsi_core::architecture::AawdsProfile;
use dsi_core::capability::CapabilityPackage;
use dsi_core::dna::load_and_verify_dna;
use dsi_core::evaluation::EvaluationReport;
use dsi_core::interface::ViewSpec;
use dsi_core::ipc::IpcEnvelope;
use dsi_core::lineage::LineageRecord;
use dsi_core::task::TaskRecord;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

#[test]
fn verifies_specifications_dna_markdown_hashes() {
    let spec_dir = repo_root().join("specifications");
    let bundle = load_and_verify_dna(&spec_dir).expect("DNA manifest must verify cleanly");
    assert!(bundle.documents.contains_key("GENESIS.md"));
    assert!(bundle.documents.contains_key("CONSTITUTION.md"));
    assert!(bundle.documents.contains_key("TRANSMUTATION.md"));
    assert!(bundle.documents.contains_key("TRANSFIGURATION.md"));
}

#[test]
fn validates_contract_fixtures() {
    let fixtures = repo_root().join("contracts/fixtures");

    let ipc: IpcEnvelope =
        serde_json::from_str(&std::fs::read_to_string(fixtures.join("ipc.valid.json")).unwrap())
            .unwrap();
    assert_eq!(ipc.protocol_version, 1);

    let arch_valid: AawdsProfile = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("architecture.valid.json")).unwrap(),
    )
    .unwrap();
    arch_valid.validate().unwrap();

    let arch_invalid: AawdsProfile = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("architecture.invalid.json")).unwrap(),
    )
    .unwrap();
    assert!(arch_invalid.validate().is_err());

    let task: TaskRecord =
        serde_json::from_str(&std::fs::read_to_string(fixtures.join("task.valid.json")).unwrap())
            .unwrap();
    assert_eq!(task.agent_id, "agent-root-01");

    let cap: CapabilityPackage = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("capability.valid.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(cap.package_id, "inventory.sku_normaliser");

    let eval: EvaluationReport = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("evaluation.valid.json")).unwrap(),
    )
    .unwrap();
    assert!(eval.passed);

    let view_valid: ViewSpec = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("interface.valid.json")).unwrap(),
    )
    .unwrap();
    view_valid.validate(&["inventory.accept_match"]).unwrap();
    assert!(view_valid.validate(&["other.op"]).is_err());

    let view_invalid_res: Result<ViewSpec, _> = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("interface.invalid.json")).unwrap(),
    );
    assert!(view_invalid_res.is_err());

    let lineage_valid: LineageRecord = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("lineage.valid.json")).unwrap(),
    )
    .unwrap();
    lineage_valid.validate().unwrap();

    let lineage_invalid: LineageRecord = serde_json::from_str(
        &std::fs::read_to_string(fixtures.join("lineage.invalid.json")).unwrap(),
    )
    .unwrap();
    assert!(lineage_invalid.validate().is_err());
}
