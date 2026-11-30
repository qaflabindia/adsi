use crate::propagation::identity::list_registry_instances;
use rusqlite::{params, Connection};
use std::path::Path;

/// Immediately terminate/revoke an instance (and optionally all its descendants) independently
/// of agent cooperation (`AGT-09`).
pub fn terminate_instance_tree(
    data_dir: &Path,
    target_agent_id: &str,
    recursive: bool,
) -> Result<Vec<String>, String> {
    let all = list_registry_instances(data_dir)?;
    let mut to_halt = vec![target_agent_id.to_string()];

    if recursive {
        let mut idx = 0;
        while idx < to_halt.len() {
            let cur = to_halt[idx].clone();
            for inst in &all {
                if inst.parent_agent_id.as_deref() == Some(cur.as_str())
                    && !to_halt.contains(&inst.agent_id)
                {
                    to_halt.push(inst.agent_id.clone());
                }
            }
            idx += 1;
        }
    }

    let conn = Connection::open(data_dir.join("registry/registry.sqlite"))
        .map_err(|e| e.to_string())?;
    for id in &to_halt {
        conn.execute(
            "UPDATE instances SET status = 'terminated', can_propagate = 0 WHERE agent_id = ?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(to_halt)
}
