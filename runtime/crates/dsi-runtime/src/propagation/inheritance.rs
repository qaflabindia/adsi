use crate::envelope::persistence::InstanceStore;
use crate::evolution::package_store::{get_active_skill, save_skill_package};
use dsi_core::capability::LifecycleState;
use dsi_core::lineage::InheritedPackageRef;
use std::path::Path;

/// Selectively inherit only explicitly approved verified active packages (never secrets or private history).
pub fn inherit_selected_packages(
    parent_store: &InstanceStore,
    child_store: &InstanceStore,
    data_dir: &Path,
    package_ids: &[String],
    now_ms: i64,
) -> Result<Vec<InheritedPackageRef>, String> {
    let mut inherited = Vec::new();
    for pid in package_ids {
        let pkg = get_active_skill(parent_store, pid)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("cannot inherit '{pid}': not an active verified package on parent"))?;
        let hash = pkg
            .content_hash
            .clone()
            .ok_or_else(|| format!("package '{pid}' missing content_hash"))?;

        // Verify immutable package artifact exists in shared_packages
        let shared_path = data_dir
            .join("registry/shared_packages")
            .join(format!("{hash}.json"));
        if !shared_path.exists() {
            return Err(format!("immutable package missing in shared_packages: {hash}"));
        }

        let mut child_pkg = pkg.clone();
        child_pkg.lifecycle_state = LifecycleState::Active;
        save_skill_package(child_store, &child_pkg, now_ms).map_err(|e| e.to_string())?;

        inherited.push(InheritedPackageRef {
            package_id: pkg.package_id,
            version: pkg.version,
            content_hash: hash,
        });
    }
    Ok(inherited)
}
