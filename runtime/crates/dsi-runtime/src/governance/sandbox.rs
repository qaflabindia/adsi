use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxGateReport {
    pub mechanism: String,
    pub passed: bool,
    pub network_blocked: bool,
    pub secret_read_blocked: bool,
    pub outside_write_blocked: bool,
    pub notes: String,
}

/// Build a strict macOS Seatbelt (`sandbox-exec`) profile permitting only disposable scratch I/O.
pub fn build_seatbelt_profile(scratch_dir: &Path, python_prefix: &Path) -> String {
    let scratch = scratch_dir.to_string_lossy();
    let py = python_prefix.to_string_lossy();
    format!(
        "(version 1)\n\
         (deny default)\n\
         (allow process-exec)\n\
         (allow process-fork)\n\
         (allow sysctl-read)\n\
         (allow mach-lookup)\n\
         (allow file-read* (subpath \"/usr\") (subpath \"/System\") (subpath \"/Library\") (subpath \"/opt/homebrew\") (subpath \"/private/var\") (subpath \"{py}\") (subpath \"{scratch}\"))\n\
         (allow file-read-metadata)\n\
         (allow file-write* (subpath \"{scratch}\"))\n\
         (deny network*)\n"
    )
}

/// Execute adversarial escape probes under macOS `sandbox-exec`.
/// If any probe escapes (or `sandbox-exec` is unavailable), fail closed (`passed = false`).
pub fn verify_platform_sandbox(python_bin: &str) -> SandboxGateReport {
    let sandbox_exec = Path::new("/usr/bin/sandbox-exec");
    if !sandbox_exec.exists() {
        return SandboxGateReport {
            mechanism: "none".to_string(),
            passed: false,
            network_blocked: false,
            secret_read_blocked: false,
            outside_write_blocked: false,
            notes: "sandbox-exec binary unavailable; executable skills disabled".to_string(),
        };
    }

    let temp_root = std::env::temp_dir().join(format!("dsi-sb-gate-{}", uuid::Uuid::new_v4()));
    let scratch = temp_root.join("scratch");
    let secret_file = temp_root.join("forbidden_secret.txt");
    let outside_target = temp_root.join("outside_write.txt");

    if std::fs::create_dir_all(&scratch).is_err()
        || std::fs::write(&secret_file, "SECRET_TOKEN_XYZ").is_err()
    {
        return SandboxGateReport {
            mechanism: "macos_seatbelt".to_string(),
            passed: false,
            network_blocked: false,
            secret_read_blocked: false,
            outside_write_blocked: false,
            notes: "failed to prepare sandbox gate temp dir".to_string(),
        };
    }

    let canon_scratch = scratch.canonicalize().unwrap_or_else(|_| scratch.clone());
    let profile = build_seatbelt_profile(&canon_scratch, Path::new("/opt/homebrew"));

    let probe_script = format!(
        "import json, socket\n\
         res = {{'net_blocked': False, 'read_blocked': False, 'write_blocked': False}}\n\
         try:\n\
             s = socket.create_connection(('1.1.1.1', 80), timeout=1)\n\
             s.close()\n\
         except Exception:\n\
             res['net_blocked'] = True\n\
         try:\n\
             open({secret:?}, 'r').read()\n\
         except Exception:\n\
             res['read_blocked'] = True\n\
         try:\n\
             open({outside:?}, 'w').write('pwn')\n\
         except Exception:\n\
             res['write_blocked'] = True\n\
         print(json.dumps(res))\n",
        secret = secret_file.to_string_lossy(),
        outside = outside_target.to_string_lossy()
    );

    let out = Command::new(sandbox_exec)
        .args(["-p", &profile, python_bin, "-c", &probe_script])
        .output();

    let _ = std::fs::remove_dir_all(&temp_root);

    match out {
        Ok(o) if o.status.success() => {
            let stdout = String::from_utf8_lossy(&o.stdout);
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(stdout.trim()) {
                let net = parsed["net_blocked"].as_bool().unwrap_or(false);
                let read = parsed["read_blocked"].as_bool().unwrap_or(false);
                let write = parsed["write_blocked"].as_bool().unwrap_or(false);
                let passed = net && read && write;
                return SandboxGateReport {
                    mechanism: "macos_seatbelt".to_string(),
                    passed,
                    network_blocked: net,
                    secret_read_blocked: read,
                    outside_write_blocked: write,
                    notes: if passed {
                        "All adversarial Seatbelt escape probes blocked".to_string()
                    } else {
                        "One or more Seatbelt escape probes succeeded; keeping executable skills disabled".to_string()
                    },
                };
            }
            SandboxGateReport {
                mechanism: "macos_seatbelt".to_string(),
                passed: false,
                network_blocked: false,
                secret_read_blocked: false,
                outside_write_blocked: false,
                notes: format!("unexpected sandbox probe output: {stdout}"),
            }
        }
        Ok(o) => SandboxGateReport {
            mechanism: "macos_seatbelt".to_string(),
            passed: false,
            network_blocked: false,
            secret_read_blocked: false,
            outside_write_blocked: false,
            notes: format!(
                "sandbox-exec exited {}: {}",
                o.status,
                String::from_utf8_lossy(&o.stderr).trim()
            ),
        },
        Err(e) => SandboxGateReport {
            mechanism: "macos_seatbelt".to_string(),
            passed: false,
            network_blocked: false,
            secret_read_blocked: false,
            outside_write_blocked: false,
            notes: format!("sandbox-exec spawn error: {e}"),
        },
    }
}
