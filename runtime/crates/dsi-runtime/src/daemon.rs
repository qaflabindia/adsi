use crate::capability::keychain::CredentialStore;
use crate::capability::llm_broker::{ChatMessage, LlmBroker};
use crate::control::continuity::{
    export_data, manage_memory, manage_schedule, reconcile_task, reflect,
};
use crate::control::dispatcher::{
    authorise_task, complete_task, propose_task, request_tool, resolve_approval, DispatchCtx,
};
use crate::control::evolution::{
    handle_evaluate_skill, handle_invoke_skill, handle_list_skills, handle_promote_skill,
    handle_propose_skill, handle_rollback_skill,
};
use crate::control::propagation::{
    handle_approve_propagation, handle_list_instances, handle_propose_propagation,
    handle_terminate_tree,
};
use crate::control::recovery::recover_interrupted_tasks;
use crate::control::transfiguration::{render_view, submit_view_action};
use crate::control::worker_mgr::{default_python_bin, run_worker_step, WorkerConfig};
use crate::envelope::persistence::{
    BrainConfig, EventRow, InstanceStore, MessageRow, UsageEntry,
};
use crate::envelope::{germinate_for_agent, now_ms, RuntimeStatus};
use crate::governance::audit::redact_secrets;
use crate::governance::budgets::{check_budget, estimate_cost_usd, BudgetLimits};
use crate::governance::ensure_brain_acquired;
use crate::propagation::identity::load_registry_instance;
use dsi_core::ipc::{ErrorCode, IpcEnvelope, IpcError, IpcKind, IpcMethod};
use dsi_core::task::BrainReadiness;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tokio::sync::{broadcast, watch};

pub struct DaemonState {
    pub agent_id: String,
    pub spec_dir: PathBuf,
    pub data_dir: PathBuf,
    pub eval_dir: PathBuf,
    pub ui_dir: Option<PathBuf>,
    pub store: Mutex<InstanceStore>,
    pub keychain: CredentialStore,
    pub broker: LlmBroker,
    pub worker_cfg: WorkerConfig,
    pub budgets: BudgetLimits,
    pub event_tx: broadcast::Sender<EventRow>,
    pub active_cancel: Mutex<Option<watch::Sender<bool>>>,
    pub halted: AtomicBool,
}

impl DaemonState {
    pub fn bootstrap(
        repo_root: PathBuf,
        spec_dir: PathBuf,
        data_dir: PathBuf,
        keychain: CredentialStore,
    ) -> Result<Self, String> {
        Self::bootstrap_agent(repo_root, spec_dir, data_dir, keychain, "agent-root-01")
    }

    pub fn bootstrap_agent(
        repo_root: PathBuf,
        spec_dir: PathBuf,
        data_dir: PathBuf,
        keychain: CredentialStore,
        agent_id_in: &str,
    ) -> Result<Self, String> {
        let agent_id = agent_id_in.to_string();
        let state_db = data_dir.join("instances").join(&agent_id).join("state.sqlite");
        let store = InstanceStore::open(&state_db).map_err(|e| e.to_string())?;
        let brain_cfg = store.load_brain_config().map_err(|e| e.to_string())?;
        let broker = LlmBroker::new(keychain.clone());
        let has_key = broker.has_verified_key(brain_cfg.as_ref());

        let (status, _dna, _profile) =
            germinate_for_agent(&spec_dir, &data_dir, &agent_id, has_key).map_err(|e| e.to_string())?;
        let recovered = recover_interrupted_tasks(&store, &agent_id)?;

        let workspace_dir = data_dir.join("instances").join(&agent_id).join("workspace");
        let worker_cfg = WorkerConfig {
            python_bin: default_python_bin(&repo_root),
            intelligence_dir: repo_root.join("intelligence"),
            spec_dir: spec_dir.clone(),
            workspace_dir,
        };

        let ts = now_ms();
        let _ = store.append_audit(
            ts,
            &agent_id,
            None,
            "dsi-runtime",
            "germinate",
            &json!({
                "dna_version": status.dna_version,
                "dna_files_verified": status.dna_files_verified,
                "brain_readiness": status.brain_readiness,
                "recovered_uncertain_tasks": recovered
            })
            .to_string(),
        );

        let ui_dir = std::env::var("DSI_UI_DIR")
            .map(PathBuf::from)
            .ok()
            .or_else(|| Some(repo_root.join("interface/dist")))
            .filter(|p| p.join("index.html").is_file());

        let (event_tx, _) = broadcast::channel(256);
        Ok(Self {
            agent_id,
            spec_dir,
            data_dir,
            eval_dir: repo_root.join("evaluations"),
            ui_dir,
            store: Mutex::new(store),
            keychain,
            broker,
            worker_cfg,
            budgets: BudgetLimits::default(),
            event_tx,
            active_cancel: Mutex::new(None),
            halted: AtomicBool::new(false),
        })
    }

    pub fn current_status(&self) -> Result<(RuntimeStatus, Option<BrainConfig>, f64), String> {
        let store = self.store.lock().map_err(|_| "store lock poisoned".to_string())?;
        let cfg = store.load_brain_config().map_err(|e| e.to_string())?;
        let spent = store.total_usage_usd().map_err(|e| e.to_string())?;
        drop(store);

        let has_key = self.broker.has_verified_key(cfg.as_ref());
        let (status, _, _) =
            germinate_for_agent(&self.spec_dir, &self.data_dir, &self.agent_id, has_key)
                .map_err(|e| e.to_string())?;
        Ok((status, cfg, spent))
    }

    fn emit_event(&self, task_id: Option<&str>, event_type: &str, payload: Value) {
        let ts = now_ms();
        let payload_json = payload.to_string();
        if let Ok(store) = self.store.lock()
            && let Ok(event_id) =
                store.record_event(&self.agent_id, task_id, event_type, &payload_json, ts)
        {
            let _ = self.event_tx.send(EventRow {
                event_id,
                agent_id: self.agent_id.clone(),
                task_id: task_id.map(str::to_string),
                event_type: event_type.to_string(),
                payload_json,
                created_at_ms: ts,
            });
        }
    }

    pub async fn handle_envelope(&self, req: IpcEnvelope) -> IpcEnvelope {
        if req.protocol_version != 1 {
            return err_env(
                &req,
                ErrorCode::InvalidSchema,
                "unsupported protocol_version",
                false,
            );
        }
        if let Ok(Some(reg)) = load_registry_instance(&self.data_dir, &self.agent_id)
            && reg.status != "active"
        {
            return err_env(
                &req,
                ErrorCode::PermissionDenied,
                &format!("instance '{}' is {}", self.agent_id, reg.status),
                false,
            );
        }
        let Some(method) = req.method.clone() else {
            return err_env(&req, ErrorCode::UnknownMethod, "missing method", false);
        };

        let result = match method {
            IpcMethod::GetBrainStatus => self.handle_get_brain_status(),
            IpcMethod::ConfigureBrain => self.handle_configure_brain(&req.payload),
            IpcMethod::DiscoverEnvironment => self.handle_discover().await,
            IpcMethod::SubmitMessage => self.handle_submit_message(&req.payload).await,
            IpcMethod::ProposeTask => self.handle_propose_task(&req.payload).await,
            IpcMethod::AuthoriseTask => self.handle_authorise_task(&req.payload),
            IpcMethod::RequestTool => self.handle_request_tool(&req.payload).await,
            IpcMethod::ApproveAction => self.handle_approval(&req.payload, true).await,
            IpcMethod::DenyAction => self.handle_approval(&req.payload, false).await,
            IpcMethod::RevokeGrant => self.handle_revoke_grant(&req.payload),
            IpcMethod::GetArtefact => self.handle_get_artefact(&req.payload),
            IpcMethod::PauseTask => self.handle_complete_or_pause(&req.payload),
            IpcMethod::CancelTask => self.handle_cancel_or_task(&req.payload),
            IpcMethod::ReconcileTask => reconcile_task(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::ManageSchedule => manage_schedule(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::ManageMemory => manage_memory(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::ExportData => export_data(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::Reflect => reflect(&self.dispatch_ctx(&[])).await,
            IpcMethod::EmergencyStop => self.handle_emergency_stop(&req.payload),
            IpcMethod::ListSkills => handle_list_skills(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::ProposeSkill => {
                let (status, _, _) = self
                    .current_status()
                    .map_err(|e| (ErrorCode::InternalError, e))
                    .unwrap_or_else(|_| (fallback_dormant(&self.data_dir), None, 0.0));
                handle_propose_skill(&self.dispatch_ctx(&[]), &status.brain_readiness, &req.payload)
                    .await
            }
            IpcMethod::EvaluateSkill => {
                let (status, _, _) = self
                    .current_status()
                    .map_err(|e| (ErrorCode::InternalError, e))
                    .unwrap_or_else(|_| (fallback_dormant(&self.data_dir), None, 0.0));
                handle_evaluate_skill(
                    &self.dispatch_ctx(&[]),
                    &self.eval_dir,
                    &status.brain_readiness,
                    &req.payload,
                )
            }
            IpcMethod::PromoteSkill => {
                let (status, _, _) = self
                    .current_status()
                    .map_err(|e| (ErrorCode::InternalError, e))
                    .unwrap_or_else(|_| (fallback_dormant(&self.data_dir), None, 0.0));
                handle_promote_skill(&self.dispatch_ctx(&[]), &status.brain_readiness, &req.payload)
            }
            IpcMethod::RollbackSkill => {
                handle_rollback_skill(&self.dispatch_ctx(&[]), &req.payload)
            }
            IpcMethod::InvokeSkill => handle_invoke_skill(&self.dispatch_ctx(&[]), &req.payload),
            IpcMethod::RenderView => self.handle_render_view(&req.payload).await,
            IpcMethod::SubmitViewAction => self.handle_submit_view_action(&req.payload),
            IpcMethod::ListInstances => handle_list_instances(&self.dispatch_ctx(&[])),
            IpcMethod::ProposePropagation => {
                let (status, _, _) = self
                    .current_status()
                    .map_err(|e| (ErrorCode::InternalError, e))
                    .unwrap_or_else(|_| (fallback_dormant(&self.data_dir), None, 0.0));
                handle_propose_propagation(
                    &self.dispatch_ctx(&[]),
                    &status.brain_readiness,
                    &req.payload,
                )
                .await
            }
            IpcMethod::ApprovePropagation => {
                let (status, _, _) = self
                    .current_status()
                    .map_err(|e| (ErrorCode::InternalError, e))
                    .unwrap_or_else(|_| (fallback_dormant(&self.data_dir), None, 0.0));
                handle_approve_propagation(
                    &self.dispatch_ctx(&[]),
                    &status.dna_version,
                    &req.payload,
                )
            }
            IpcMethod::ListTasks => self.handle_list_tasks_and_conversations(),
            IpcMethod::GetTask => self.handle_get_task_or_messages(&req.payload),
            IpcMethod::SubscribeEvents => self.handle_list_events(&req.payload),
            _ => Err((
                ErrorCode::UnknownMethod,
                format!("method {:?} is scheduled for a later phase", method),
            )),
        };

        match result {
            Ok(payload) => IpcEnvelope {
                protocol_version: 1,
                message_id: uuid::Uuid::new_v4().to_string(),
                correlation_id: Some(req.message_id),
                agent_id: Some(self.agent_id.clone()),
                task_id: req.task_id,
                timestamp_ms: Some(now_ms().max(0) as u64),
                kind: IpcKind::Response,
                method: Some(method),
                timeout_ms: None,
                payload,
                error: None,
                event_id: None,
            },
            Err((code, msg)) => err_env(&req, code, &msg, false),
        }
    }

    fn handle_get_brain_status(&self) -> Result<Value, (ErrorCode, String)> {
        let (status, cfg, spent) = self
            .current_status()
            .map_err(|e| (ErrorCode::InternalError, e))?;
        let audit_res = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?
            .verify_audit_chain();
        let (audit_verified, audit_entries) = match audit_res {
            Ok(n) => (true, n),
            Err(_) => (false, 0),
        };
        Ok(json!({
            "status": status,
            "brain": cfg,
            "total_usage_usd": spent,
            "budgets": {
                "max_total_usd": self.budgets.max_total_usd,
                "max_tokens_per_turn": self.budgets.max_tokens_per_turn
            },
            "halted": self.halted.load(Ordering::SeqCst),
            "audit_verified": audit_verified,
            "audit_entries_verified": audit_entries
        }))
    }

    fn handle_configure_brain(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let provider = payload["provider"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing provider".into()))?
            .trim()
            .to_lowercase();
        let model = payload["model"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing model".into()))?
            .trim()
            .to_string();
        let api_key = payload["api_key"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing api_key".into()))?
            .trim()
            .to_string();
        if model.is_empty() || api_key.is_empty() {
            return Err((
                ErrorCode::InvalidSchema,
                "model and api_key must be non-empty".into(),
            ));
        }

        let endpoint = match payload["endpoint"].as_str() {
            Some(ep) if !ep.trim().is_empty() => ep.trim().to_string(),
            _ => LlmBroker::default_endpoint(&provider)
                .map_err(|e| (ErrorCode::InvalidSchema, e.to_string()))?,
        };

        let account = format!("{}:{}", self.agent_id, provider);
        self.keychain
            .set_secret(&account, &api_key)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;

        let ts = now_ms();
        let cfg = BrainConfig {
            provider: provider.clone(),
            model: model.clone(),
            endpoint,
            keychain_account: account,
            verified_at_ms: Some(ts),
        };
        {
            let store = self
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            store
                .save_brain_config(&cfg)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            let _ = store.append_audit(
                ts,
                &self.agent_id,
                None,
                "owner",
                "configure_brain",
                &json!({ "provider": provider, "model": model, "key_stored_in": "keychain" })
                    .to_string(),
            );
        }

        self.halted.store(false, Ordering::SeqCst);
        self.emit_event(
            None,
            "brain_status_changed",
            json!({ "brain_readiness": "brain_acquired", "provider": provider, "model": model }),
        );

        self.handle_get_brain_status()
    }

    async fn handle_discover(&self) -> Result<Value, (ErrorCode, String)> {
        let (status, cfg, _) = self
            .current_status()
            .map_err(|e| (ErrorCode::InternalError, e))?;
        let worker_out = run_worker_step(
            &self.worker_cfg,
            IpcMethod::DiscoverEnvironment,
            json!({
                "brain_ready": status.brain_readiness == BrainReadiness::BrainAcquired,
                "provider": cfg.as_ref().map(|c| c.provider.as_str()),
                "model": cfg.as_ref().map(|c| c.model.as_str()),
                "workspace_dir": self.worker_cfg.workspace_dir.to_string_lossy()
            }),
        )
        .await
        .map_err(|e| (ErrorCode::InternalError, e))?;

        let dna_bundle = dsi_core::dna::load_and_verify_dna(&self.spec_dir)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let dna_docs: Vec<Value> = dna_bundle
            .manifest
            .files
            .iter()
            .map(|(name, meta)| {
                json!({
                    "filename": name,
                    "version": meta.version,
                    "sha256": meta.sha256,
                    "bytes": meta.bytes,
                    "content": dna_bundle.documents.get(name).cloned().unwrap_or_default()
                })
            })
            .collect();

        Ok(json!({
            "runtime": status,
            "worker_discovery": worker_out,
            "dna_manifest": {
                "dna_version": dna_bundle.manifest.dna_version,
                "frameworks": dna_bundle.manifest.frameworks,
                "documents": dna_docs
            }
        }))
    }

    async fn handle_submit_message(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        if self.halted.load(Ordering::SeqCst) {
            return Err((
                ErrorCode::Conflict,
                "runtime halted by emergency_stop; reconfigure or restart to resume".into(),
            ));
        }

        let conv_id = payload["conversation_id"]
            .as_str()
            .unwrap_or("conv-default")
            .to_string();
        let content = payload["content"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing content".into()))?
            .trim()
            .to_string();
        if content.is_empty() {
            return Err((ErrorCode::InvalidSchema, "content cannot be empty".into()));
        }

        let (status, cfg_opt, _) = self
            .current_status()
            .map_err(|e| (ErrorCode::InternalError, e))?;

        let ts = now_ms();
        let user_msg = MessageRow {
            message_id: uuid::Uuid::new_v4().to_string(),
            conversation_id: conv_id.clone(),
            role: "user".to_string(),
            content: content.clone(),
            provenance_json: None,
            created_at_ms: ts,
        };

        let derived_title: String = payload["title"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                let first_line = content.lines().next().unwrap_or("Mission Session").trim();
                let mut t: String = first_line.chars().take(44).collect();
                if first_line.chars().count() > 44 {
                    t.push('…');
                }
                t
            });

        let history = {
            let store = self
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            store
                .ensure_conversation(&conv_id, &self.agent_id, &derived_title, ts)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            store
                .append_message(&user_msg)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            check_budget(&store, &self.budgets).map_err(|e| (ErrorCode::BudgetExceeded, e))?;
            store
                .list_messages(&conv_id)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
        };

        self.emit_event(
            None,
            "message_appended",
            json!({ "conversation_id": conv_id, "message": user_msg }),
        );

        if let Err(reason) = ensure_brain_acquired(&status.brain_readiness, "submit_message") {
            return Err((ErrorCode::PermissionDenied, reason));
        }
        let cfg = cfg_opt.ok_or((ErrorCode::PermissionDenied, "brain not configured".into()))?;

        let worker_plan = run_worker_step(
            &self.worker_cfg,
            IpcMethod::SubmitMessage,
            json!({
                "brain_ready": true,
                "conversation_id": conv_id,
                "history": history.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
                "user_message": content
            }),
        )
        .await
        .map_err(|e| (ErrorCode::InternalError, e))?;

        let system_prompt = worker_plan["system_prompt"]
            .as_str()
            .unwrap_or("You are Agent-DSI.")
            .to_string();
        let chat_msgs: Vec<ChatMessage> = history
            .iter()
            .map(|m| ChatMessage {
                role: m.role.clone(),
                content: m.content.clone(),
            })
            .collect();

        let (cancel_tx, cancel_rx) = watch::channel(false);
        {
            let mut slot = self
                .active_cancel
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            *slot = Some(cancel_tx);
        }

        let stream_msg_id = uuid::Uuid::new_v4().to_string();
        let mut streamed_buf = String::new();
        let completion = self
            .broker
            .complete_streamed(&cfg, &system_prompt, &chat_msgs, cancel_rx, |delta| {
                streamed_buf.push_str(delta);
                self.emit_event(
                    None,
                    "chat_delta",
                    json!({
                        "conversation_id": conv_id,
                        "message_id": stream_msg_id,
                        "delta": delta
                    }),
                );
            })
            .await;

        {
            if let Ok(mut slot) = self.active_cancel.lock() {
                *slot = None;
            }
        }

        let secret = self.keychain.get_secret(&cfg.keychain_account).unwrap_or_default();
        match completion {
            Ok(done) => {
                let clean_text = redact_secrets(&done.text, &[&secret]);
                let reply_ts = now_ms();
                let assistant_msg = MessageRow {
                    message_id: stream_msg_id,
                    conversation_id: conv_id.clone(),
                    role: "assistant".to_string(),
                    content: clean_text.clone(),
                    provenance_json: Some(
                        json!({ "provider": cfg.provider, "model": cfg.model }).to_string(),
                    ),
                    created_at_ms: reply_ts,
                };
                let cost = estimate_cost_usd(done.prompt_tokens, done.completion_tokens);
                {
                    let store = self
                        .store
                        .lock()
                        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
                    store
                        .append_message(&assistant_msg)
                        .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
                    let _ = store.record_usage(&UsageEntry {
                        usage_id: uuid::Uuid::new_v4().to_string(),
                        task_id: None,
                        provider: cfg.provider.clone(),
                        model: cfg.model.clone(),
                        prompt_tokens: done.prompt_tokens,
                        completion_tokens: done.completion_tokens,
                        estimated_cost_usd: cost,
                        is_estimated: done.is_estimated,
                        created_at_ms: reply_ts,
                    });
                    let _ = store.append_audit(
                        reply_ts,
                        &self.agent_id,
                        None,
                        "llm_broker",
                        "complete_model",
                        &json!({
                            "provider": cfg.provider,
                            "model": cfg.model,
                            "prompt_tokens": done.prompt_tokens,
                            "completion_tokens": done.completion_tokens
                        })
                        .to_string(),
                    );
                }
                self.emit_event(
                    None,
                    "chat_done",
                    json!({
                        "conversation_id": conv_id,
                        "message": assistant_msg,
                        "usage": {
                            "prompt_tokens": done.prompt_tokens,
                            "completion_tokens": done.completion_tokens,
                            "estimated_cost_usd": cost
                        }
                    }),
                );
                Ok(json!({ "message": assistant_msg, "cancelled": false }))
            }
            Err(crate::capability::llm_broker::BrokerError::Cancelled) => {
                let reply_ts = now_ms();
                let partial = format!("{}\n\n[stream cancelled by owner]", streamed_buf);
                let assistant_msg = MessageRow {
                    message_id: stream_msg_id,
                    conversation_id: conv_id.clone(),
                    role: "assistant".to_string(),
                    content: partial,
                    provenance_json: Some(json!({ "cancelled": true }).to_string()),
                    created_at_ms: reply_ts,
                };
                if let Ok(store) = self.store.lock() {
                    let _ = store.append_message(&assistant_msg);
                }
                self.emit_event(
                    None,
                    "chat_cancelled",
                    json!({ "conversation_id": conv_id, "message": assistant_msg }),
                );
                Ok(json!({ "message": assistant_msg, "cancelled": true }))
            }
            Err(err) => Err((
                ErrorCode::InternalError,
                redact_secrets(&err.to_string(), &[&secret]),
            )),
        }
    }

    fn handle_cancel(&self) -> Result<Value, (ErrorCode, String)> {
        if let Ok(slot) = self.active_cancel.lock()
            && let Some(tx) = slot.as_ref()
        {
            let _ = tx.send(true);
            return Ok(json!({ "cancelled": true }));
        }
        Ok(json!({ "cancelled": false }))
    }

    fn dispatch_ctx<'a>(&'a self, secret_holder: &'a [&'a str]) -> DispatchCtx<'a> {
        DispatchCtx {
            agent_id: &self.agent_id,
            data_dir: &self.data_dir,
            store: &self.store,
            worker_cfg: &self.worker_cfg,
            event_tx: &self.event_tx,
            known_secrets: secret_holder,
        }
    }

    fn current_secret_string(&self) -> String {
        let account = self
            .store
            .lock()
            .ok()
            .and_then(|s| s.load_brain_config().ok().flatten())
            .map(|c| c.keychain_account)
            .unwrap_or_default();
        if account.is_empty() {
            String::new()
        } else {
            self.keychain.get_secret(&account).unwrap_or_default()
        }
    }

    async fn handle_propose_task(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        propose_task(&self.dispatch_ctx(&holder), payload).await
    }

    fn handle_authorise_task(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        authorise_task(&self.dispatch_ctx(&holder), payload)
    }

    async fn handle_request_tool(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        if self.halted.load(Ordering::SeqCst) {
            return Err((ErrorCode::Conflict, "runtime halted by emergency_stop".into()));
        }
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        request_tool(&self.dispatch_ctx(&holder), payload).await
    }

    async fn handle_approval(&self, payload: &Value, approved: bool) -> Result<Value, (ErrorCode, String)> {
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        resolve_approval(&self.dispatch_ctx(&holder), payload, approved).await
    }

    fn handle_revoke_grant(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let grant_id = payload["grant_id"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing grant_id".into()))?;
        let store = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        store
            .revoke_grant(grant_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        Ok(json!({ "revoked": true, "grant_id": grant_id }))
    }

    fn handle_get_artefact(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let task_id = payload["task_id"].as_str();
        let store = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let artifacts = store
            .list_artifacts(task_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        if let Some(artifact_id) = payload["artifact_id"].as_str() {
            if let Some(found) = artifacts.into_iter().find(|a| a.artifact_id == artifact_id) {
                let content = std::fs::read_to_string(&found.path).ok();
                return Ok(json!({ "artifact": found, "content": content }));
            }
            return Err((ErrorCode::NotFound, format!("artifact not found: {artifact_id}")));
        }
        Ok(json!({ "artifacts": artifacts }))
    }

    fn handle_complete_or_pause(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        if payload["action"].as_str() == Some("complete") {
            let secret = self.current_secret_string();
            let holder = [secret.as_str()];
            return complete_task(&self.dispatch_ctx(&holder), payload);
        }
        Ok(json!({ "paused": true }))
    }

    fn handle_cancel_or_task(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        if let Some(task_id) = payload["task_id"].as_str() {
            let ts = now_ms();
            let store = self
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            let task = store
                .transition_task(task_id, dsi_core::task::TaskState::Cancelled, Some("cancelled by owner"), ts)
                .map_err(|e| (ErrorCode::Conflict, e))?;
            drop(store);
            self.emit_event(Some(task_id), "task_updated", json!({ "task": task }));
            return Ok(json!({ "task": task, "cancelled": true }));
        }
        self.handle_cancel()
    }

    fn handle_emergency_stop(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        if payload["action"].as_str() == Some("resume") {
            self.halted.store(false, Ordering::SeqCst);
            let ts = now_ms();
            if let Ok(store) = self.store.lock() {
                let _ = store.append_audit(
                    ts,
                    &self.agent_id,
                    None,
                    "owner",
                    "resume_from_halt",
                    &json!({ "control": "AGT-09" }).to_string(),
                );
            }
            self.emit_event(None, "emergency_stop", json!({ "halted": false, "resumed": true }));
            return Ok(json!({ "halted": false, "resumed": true }));
        }

        let explicit_target = payload["target_agent_id"].as_str();
        let target = explicit_target.unwrap_or(&self.agent_id);
        let recursive = payload["recursive"].as_bool().unwrap_or(true);
        let terminated = if explicit_target.is_some() {
            handle_terminate_tree(&self.dispatch_ctx(&[]), target, recursive)?
        } else {
            let children = crate::propagation::identity::list_registry_instances(&self.data_dir)
                .unwrap_or_default();
            let mut stopped = Vec::new();
            for inst in children {
                if inst.parent_agent_id.as_deref() == Some(self.agent_id.as_str())
                    && let Ok(t) = handle_terminate_tree(&self.dispatch_ctx(&[]), &inst.agent_id, true)
                {
                    stopped.extend(t);
                }
            }
            stopped
        };

        if target == self.agent_id {
            self.halted.store(true, Ordering::SeqCst);
            let _ = self.handle_cancel();
        }
        let ts = now_ms();
        if let Ok(store) = self.store.lock() {
            let _ = store.append_audit(
                ts,
                &self.agent_id,
                None,
                "owner",
                "emergency_stop",
                &json!({ "control": "AGT-09", "terminated": terminated }).to_string(),
            );
        }
        self.emit_event(
            None,
            "emergency_stop",
            json!({ "halted": true, "terminated": terminated }),
        );
        Ok(json!({ "halted": true, "terminated": terminated }))
    }

    async fn handle_render_view(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let (status, _, _) = self
            .current_status()
            .map_err(|e| (ErrorCode::InternalError, e))?;
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        render_view(&self.dispatch_ctx(&holder), &status.brain_readiness, payload).await
    }

    fn handle_submit_view_action(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let (status, _, _) = self
            .current_status()
            .map_err(|e| (ErrorCode::InternalError, e))?;
        let secret = self.current_secret_string();
        let holder = [secret.as_str()];
        submit_view_action(&self.dispatch_ctx(&holder), &status.brain_readiness, payload)
    }

    fn handle_list_tasks_and_conversations(&self) -> Result<Value, (ErrorCode, String)> {
        let store = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let conversations = store
            .list_conversations(&self.agent_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let tasks = store
            .list_tasks(&self.agent_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let pending_approvals = store
            .list_pending_approvals()
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let grants = store
            .list_grants(&self.agent_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        Ok(json!({
            "conversations": conversations,
            "tasks": tasks,
            "pending_approvals": pending_approvals,
            "grants": grants
        }))
    }

    fn handle_get_task_or_messages(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let store = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        if let Some(task_id) = payload["task_id"].as_str() {
            let task = store
                .get_task(task_id)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
                .ok_or((ErrorCode::NotFound, format!("task not found: {task_id}")))?;
            let steps = store
                .list_task_steps(task_id)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            let artifacts = store
                .list_artifacts(Some(task_id))
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            return Ok(json!({ "task": task, "steps": steps, "artifacts": artifacts }));
        }
        let conv_id = payload["conversation_id"].as_str().unwrap_or("conv-default");
        let messages = store
            .list_messages(conv_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        Ok(json!({ "conversation_id": conv_id, "messages": messages }))
    }

    fn handle_list_events(&self, payload: &Value) -> Result<Value, (ErrorCode, String)> {
        let since = payload["since_event_id"].as_i64().unwrap_or(0);
        let store = self
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let events = store
            .list_events_since(since)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let audit_log = store
            .list_recent_audit(100)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let audit_verified = store.verify_audit_chain();
        Ok(json!({
            "events": events,
            "audit_log": audit_log,
            "audit_verified": audit_verified.is_ok(),
            "audit_entries_verified": audit_verified.unwrap_or(0)
        }))
    }
}

fn fallback_dormant(data_dir: &std::path::Path) -> RuntimeStatus {
    RuntimeStatus {
        agent_id: "agent-root-01".to_string(),
        dna_version: "0.1.0".to_string(),
        dna_files_verified: 0,
        brain_readiness: BrainReadiness::DormantNoBrain,
        transmutation_unlocked: false,
        transfiguration_unlocked: false,
        executable_skills_enabled: false,
        data_dir: data_dir.to_path_buf(),
    }
}

fn err_env(req: &IpcEnvelope, code: ErrorCode, msg: &str, retryable: bool) -> IpcEnvelope {
    IpcEnvelope {
        protocol_version: 1,
        message_id: uuid::Uuid::new_v4().to_string(),
        correlation_id: Some(req.message_id.clone()),
        agent_id: req.agent_id.clone(),
        task_id: req.task_id.clone(),
        timestamp_ms: Some(now_ms().max(0) as u64),
        kind: IpcKind::Error,
        method: req.method.clone(),
        timeout_ms: None,
        payload: json!({}),
        error: Some(IpcError {
            code,
            message: msg.to_string(),
            retryable,
        }),
        event_id: None,
    }
}
