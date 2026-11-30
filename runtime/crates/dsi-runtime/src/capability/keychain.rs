use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

const SERVICE_NAME: &str = "org.agentdsi.seed.llm";

#[derive(Debug, Error)]
pub enum KeychainError {
    #[error("credential not found")]
    NotFound,
    #[error("keychain command failed: {0}")]
    Command(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Daemon-only credential store backed by macOS Keychain (or an isolated test vault dir).
#[derive(Debug, Clone)]
pub struct CredentialStore {
    test_vault_dir: Option<PathBuf>,
}

impl CredentialStore {
    pub fn from_env() -> Self {
        let test_vault_dir = std::env::var("DSI_TEST_KEYCHAIN_DIR").ok().map(PathBuf::from);
        Self { test_vault_dir }
    }

    pub fn for_test_dir(dir: &Path) -> Self {
        Self {
            test_vault_dir: Some(dir.to_path_buf()),
        }
    }

    pub fn set_secret(&self, account: &str, secret: &str) -> Result<(), KeychainError> {
        if let Some(dir) = &self.test_vault_dir {
            std::fs::create_dir_all(dir)?;
            let path = dir.join(sanitize_account(account));
            std::fs::write(&path, secret)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
            }
            return Ok(());
        }

        let output = Command::new("/usr/bin/security")
            .args([
                "add-generic-password",
                "-U",
                "-a",
                account,
                "-s",
                SERVICE_NAME,
                "-w",
                secret,
            ])
            .output()?;
        if !output.status.success() {
            return Err(KeychainError::Command(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ));
        }
        Ok(())
    }

    pub fn get_secret(&self, account: &str) -> Result<String, KeychainError> {
        if let Some(dir) = &self.test_vault_dir {
            let path = dir.join(sanitize_account(account));
            if !path.exists() {
                return Err(KeychainError::NotFound);
            }
            return Ok(std::fs::read_to_string(path)?.trim().to_string());
        }

        let output = Command::new("/usr/bin/security")
            .args([
                "find-generic-password",
                "-a",
                account,
                "-s",
                SERVICE_NAME,
                "-w",
            ])
            .output()?;
        if !output.status.success() {
            return Err(KeychainError::NotFound);
        }
        let val = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if val.is_empty() {
            return Err(KeychainError::NotFound);
        }
        Ok(val)
    }

    pub fn delete_secret(&self, account: &str) -> Result<(), KeychainError> {
        if let Some(dir) = &self.test_vault_dir {
            let path = dir.join(sanitize_account(account));
            if path.exists() {
                std::fs::remove_file(path)?;
            }
            return Ok(());
        }

        let _ = Command::new("/usr/bin/security")
            .args(["delete-generic-password", "-a", account, "-s", SERVICE_NAME])
            .output()?;
        Ok(())
    }
}

fn sanitize_account(account: &str) -> String {
    account
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}
