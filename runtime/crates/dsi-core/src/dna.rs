use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::ContractError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameworkVersions {
    pub dsi: String,
    pub aawds: String,
    pub tagof: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnaFileEntry {
    pub version: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnaManifest {
    pub schema_version: u32,
    pub dna_version: String,
    pub frameworks: FrameworkVersions,
    pub files: BTreeMap<String, DnaFileEntry>,
}

/// Verified `.md` developmental instructions loaded from `specifications/`.
#[derive(Debug, Clone)]
pub struct VerifiedDnaBundle {
    pub manifest: DnaManifest,
    pub documents: BTreeMap<String, String>,
}

/// Load `specifications/MANIFEST.json` and verify SHA-256 digests of every `.md` DNA file.
pub fn load_and_verify_dna(spec_dir: &Path) -> Result<VerifiedDnaBundle, ContractError> {
    let manifest_raw = fs::read_to_string(spec_dir.join("MANIFEST.json"))?;
    let manifest: DnaManifest = serde_json::from_str(&manifest_raw)?;
    let mut documents = BTreeMap::new();

    for (filename, entry) in &manifest.files {
        let file_path = spec_dir.join(filename);
        let bytes = fs::read(&file_path).map_err(|e| ContractError::DnaIntegrity {
            file: filename.clone(),
            reason: e.to_string(),
        })?;
        let actual_hash = sha256_hex(&bytes);
        if actual_hash != entry.sha256 {
            return Err(ContractError::DnaIntegrity {
                file: filename.clone(),
                reason: format!("expected sha256 {}, got {}", entry.sha256, actual_hash),
            });
        }
        let text = String::from_utf8(bytes).map_err(|e| ContractError::DnaIntegrity {
            file: filename.clone(),
            reason: e.to_string(),
        })?;
        documents.insert(filename.clone(), text);
    }

    Ok(VerifiedDnaBundle { manifest, documents })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}
