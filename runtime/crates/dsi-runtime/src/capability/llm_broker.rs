use crate::capability::keychain::CredentialStore;
use crate::envelope::persistence::BrainConfig;
use crate::governance::audit::redact_secrets;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use tokio::sync::watch;

#[derive(Debug, Error)]
pub enum BrokerError {
    #[error("brain not configured or missing credential")]
    NoBrain,
    #[error("unsupported provider: {0}")]
    UnsupportedProvider(String),
    #[error("request cancelled")]
    Cancelled,
    #[error("provider request failed: {0}")]
    Provider(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionResult {
    pub text: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub is_estimated: bool,
}

pub struct LlmBroker {
    client: Client,
    keychain: CredentialStore,
}

impl LlmBroker {
    pub fn new(keychain: CredentialStore) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()
            .expect("build reqwest client");
        Self { client, keychain }
    }

    pub fn has_verified_key(&self, cfg: Option<&BrainConfig>) -> bool {
        let Some(c) = cfg else {
            return false;
        };
        if c.provider == "mock_echo" {
            return self.keychain.get_secret(&c.keychain_account).is_ok();
        }
        c.verified_at_ms.is_some() && self.keychain.get_secret(&c.keychain_account).is_ok()
    }

    pub fn default_endpoint(provider: &str) -> Result<String, BrokerError> {
        match provider {
            "gemini" => Ok("https://generativelanguage.googleapis.com/v1beta".to_string()),
            "openai" => Ok("https://api.openai.com/v1".to_string()),
            "anthropic" => Ok("https://api.anthropic.com/v1".to_string()),
            "ollama" => Ok("http://127.0.0.1:11434/v1".to_string()),
            "mock_echo" => Ok("mock://local".to_string()),
            other => Err(BrokerError::UnsupportedProvider(other.to_string())),
        }
    }

    /// Execute a completion while keeping the Keychain secret confined inside the Rust broker.
    pub async fn complete_streamed<F>(
        &self,
        cfg: &BrainConfig,
        system_prompt: &str,
        messages: &[ChatMessage],
        mut cancel_rx: watch::Receiver<bool>,
        mut on_delta: F,
    ) -> Result<CompletionResult, BrokerError>
    where
        F: FnMut(&str),
    {
        let api_key = self
            .keychain
            .get_secret(&cfg.keychain_account)
            .map_err(|_| BrokerError::NoBrain)?;

        if *cancel_rx.borrow() {
            return Err(BrokerError::Cancelled);
        }

        if cfg.provider == "mock_echo" {
            let last_user = messages
                .iter()
                .rev()
                .find(|m| m.role == "user")
                .map(|m| m.content.as_str())
                .unwrap_or("");
            let chunks = [
                "Seed brain active (",
                &cfg.model,
                "). Received: ",
                last_user,
            ];
            let mut full = String::new();
            for chunk in chunks {
                if *cancel_rx.borrow() {
                    return Err(BrokerError::Cancelled);
                }
                tokio::select! {
                    _ = cancel_rx.changed() => {
                        if *cancel_rx.borrow() {
                            return Err(BrokerError::Cancelled);
                        }
                    }
                    _ = tokio::time::sleep(std::time::Duration::from_millis(15)) => {}
                }
                full.push_str(chunk);
                on_delta(chunk);
            }
            return Ok(CompletionResult {
                prompt_tokens: (system_prompt.len() / 4 + 16) as i64,
                completion_tokens: (full.len() / 4 + 4) as i64,
                text: full,
                is_estimated: true,
            });
        }

        let res = tokio::select! {
            _ = cancel_rx.changed() => {
                if *cancel_rx.borrow() {
                    return Err(BrokerError::Cancelled);
                }
                return Err(BrokerError::Cancelled);
            }
            out = self.dispatch_provider(cfg, &api_key, system_prompt, messages) => out
        };

        let completion = res.map_err(|e| {
            BrokerError::Provider(redact_secrets(&e.to_string(), &[&api_key]))
        })?;
        on_delta(&completion.text);
        Ok(completion)
    }

    async fn dispatch_provider(
        &self,
        cfg: &BrainConfig,
        api_key: &str,
        system_prompt: &str,
        messages: &[ChatMessage],
    ) -> Result<CompletionResult, BrokerError> {
        match cfg.provider.as_str() {
            "gemini" => self.call_gemini(cfg, api_key, system_prompt, messages).await,
            "openai" | "ollama" => self.call_openai_compat(cfg, api_key, system_prompt, messages).await,
            "anthropic" => self.call_anthropic(cfg, api_key, system_prompt, messages).await,
            other => Err(BrokerError::UnsupportedProvider(other.to_string())),
        }
    }

    async fn call_gemini(
        &self,
        cfg: &BrainConfig,
        api_key: &str,
        system_prompt: &str,
        messages: &[ChatMessage],
    ) -> Result<CompletionResult, BrokerError> {
        let url = format!(
            "{}/models/{}:generateContent",
            cfg.endpoint.trim_end_matches('/'),
            cfg.model
        );
        let contents: Vec<Value> = messages
            .iter()
            .map(|m| {
                let role = if m.role == "assistant" { "model" } else { "user" };
                json!({ "role": role, "parts": [{ "text": m.content }] })
            })
            .collect();
        let body = json!({
            "system_instruction": { "parts": [{ "text": system_prompt }] },
            "contents": contents
        });
        let resp = self
            .client
            .post(&url)
            .header("x-goog-api-key", api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        let status = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        if !status.is_success() {
            return Err(BrokerError::Provider(format!("HTTP {status}: {val}")));
        }
        let text = val["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let prompt_tokens = val["usageMetadata"]["promptTokenCount"].as_i64().unwrap_or(0);
        let completion_tokens = val["usageMetadata"]["candidatesTokenCount"]
            .as_i64()
            .unwrap_or(0);
        Ok(CompletionResult {
            text,
            prompt_tokens,
            completion_tokens,
            is_estimated: prompt_tokens == 0,
        })
    }

    async fn call_openai_compat(
        &self,
        cfg: &BrainConfig,
        api_key: &str,
        system_prompt: &str,
        messages: &[ChatMessage],
    ) -> Result<CompletionResult, BrokerError> {
        let url = format!("{}/chat/completions", cfg.endpoint.trim_end_matches('/'));
        let mut all_msgs = vec![json!({ "role": "system", "content": system_prompt })];
        for m in messages {
            all_msgs.push(json!({ "role": m.role, "content": m.content }));
        }
        let body = json!({ "model": cfg.model, "messages": all_msgs });
        let resp = self
            .client
            .post(&url)
            .bearer_auth(api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        let status = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        if !status.is_success() {
            return Err(BrokerError::Provider(format!("HTTP {status}: {val}")));
        }
        let text = val["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let prompt_tokens = val["usage"]["prompt_tokens"].as_i64().unwrap_or(0);
        let completion_tokens = val["usage"]["completion_tokens"].as_i64().unwrap_or(0);
        Ok(CompletionResult {
            text,
            prompt_tokens,
            completion_tokens,
            is_estimated: prompt_tokens == 0,
        })
    }

    async fn call_anthropic(
        &self,
        cfg: &BrainConfig,
        api_key: &str,
        system_prompt: &str,
        messages: &[ChatMessage],
    ) -> Result<CompletionResult, BrokerError> {
        let url = format!("{}/messages", cfg.endpoint.trim_end_matches('/'));
        let msgs: Vec<Value> = messages
            .iter()
            .map(|m| json!({ "role": m.role, "content": m.content }))
            .collect();
        let body = json!({
            "model": cfg.model,
            "max_tokens": 2048,
            "system": system_prompt,
            "messages": msgs
        });
        let resp = self
            .client
            .post(&url)
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        let status = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BrokerError::Provider(e.to_string()))?;
        if !status.is_success() {
            return Err(BrokerError::Provider(format!("HTTP {status}: {val}")));
        }
        let text = val["content"][0]["text"].as_str().unwrap_or("").to_string();
        let prompt_tokens = val["usage"]["input_tokens"].as_i64().unwrap_or(0);
        let completion_tokens = val["usage"]["output_tokens"].as_i64().unwrap_or(0);
        Ok(CompletionResult {
            text,
            prompt_tokens,
            completion_tokens,
            is_estimated: prompt_tokens == 0,
        })
    }
}
