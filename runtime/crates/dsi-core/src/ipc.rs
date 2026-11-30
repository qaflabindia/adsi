use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpcKind {
    Request,
    Response,
    Event,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpcMethod {
    Germinate,
    GetBrainStatus,
    ConfigureBrain,
    DiscoverEnvironment,
    SubmitMessage,
    ProposeTask,
    AuthoriseTask,
    ListTasks,
    GetTask,
    RequestTool,
    CompleteModel,
    SubscribeEvents,
    ApproveAction,
    DenyAction,
    PauseTask,
    CancelTask,
    ReconcileTask,
    RevokeGrant,
    GetArtefact,
    ManageSchedule,
    ManageMemory,
    Reflect,
    ListSkills,
    ProposeSkill,
    EvaluateSkill,
    PromoteSkill,
    RollbackSkill,
    InvokeSkill,
    RenderView,
    SubmitViewAction,
    ProposePropagation,
    ApprovePropagation,
    ListInstances,
    ExportData,
    EmergencyStop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    UnauthorizedPeer,
    PermissionDenied,
    ApprovalRequired,
    BudgetExceeded,
    InvalidSchema,
    PayloadTooLarge,
    SandboxDisabled,
    UnknownMethod,
    NotFound,
    Conflict,
    Timeout,
    InternalError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcEnvelope {
    pub protocol_version: u32,
    pub message_id: String,
    pub correlation_id: Option<String>,
    pub agent_id: Option<String>,
    pub task_id: Option<String>,
    pub timestamp_ms: Option<u64>,
    pub kind: IpcKind,
    pub method: Option<IpcMethod>,
    pub timeout_ms: Option<u64>,
    pub payload: Value,
    pub error: Option<IpcError>,
    pub event_id: Option<u64>,
}
