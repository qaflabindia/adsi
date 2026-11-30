import type { BrainConfigSummary, RuntimeStatus } from "../types";

export interface DaemonConnection {
  addr: string;
  token: string;
}

export interface BrainStatusResponse {
  status: RuntimeStatus;
  brain?: BrainConfigSummary | null;
  total_usage_usd: number;
  budgets?: { max_total_usd: number; max_tokens_per_turn: number };
  halted: boolean;
  audit_verified?: boolean;
  audit_entries_verified: number;
}

export interface ConversationRow {
  conversation_id: string;
  agent_id: string;
  title: string;
  created_at_ms: number;
  updated_at_ms: number;
}

export interface ChatMessageRow {
  message_id: string;
  conversation_id: string;
  role: "user" | "assistant" | string;
  content: string;
  provenance_json?: string | null;
  created_at_ms: number;
}

export interface TaskRow {
  task_id: string;
  agent_id: string;
  objective: string;
  state: string;
  reversibility: string;
  scope_grants?: string[];
  outcome_summary?: string | null;
  budget: {
    max_tokens: number;
    max_cost_usd: number;
    max_steps: number;
    max_duration_ms: number;
  };
  created_at_ms?: number;
  updated_at_ms?: number;
}

export interface TaskStepRow {
  step_id: string;
  task_id: string;
  step_index: number;
  description: string;
  status: string;
  updated_at_ms: number;
}

export interface GrantRow {
  grant_id: string;
  agent_id: string;
  task_id?: string | null;
  capability: string;
  scope: string;
  reversibility: string;
  expires_at_ms?: number | null;
  revoked: boolean;
  created_at_ms: number;
}

export interface ApprovalRow {
  approval_id: string;
  task_id: string;
  action_summary: string;
  target: string;
  reversibility: string;
  status: string;
  expires_at_ms?: number | null;
}

export interface ArtifactRow {
  artifact_id: string;
  task_id?: string | null;
  path: string;
  sha256: string;
  media_type: string;
  provenance_json?: string | null;
  created_at_ms: number;
}

export interface ScheduleRow {
  schedule_id: string;
  label: string;
  cron_or_once: string;
  next_run_ms: number;
  missed_count: number;
  status: string;
  enabled: boolean;
}

export interface MemoryRow {
  memory_id: string;
  epistemic_label: string;
  content: string;
  source_ref?: string | null;
  corrected_from_id?: string | null;
  updated_at_ms: number;
}

export interface SkillRow {
  package_id: string;
  version: string;
  content_hash?: string | null;
  kind: string;
  lifecycle_state: string;
  description: string;
  supersedes_version?: string | null;
}

export interface SandboxGateReport {
  mechanism: string;
  passed: boolean;
  network_blocked: boolean;
  secret_read_blocked: boolean;
  outside_write_blocked: boolean;
  notes: string;
}

export interface InstanceRow {
  agent_id: string;
  parent_agent_id?: string | null;
  generation_depth: number;
  max_depth: number;
  can_propagate: boolean;
  lineage_budget_usd: number;
  spent_budget_usd: number;
  status: string;
}

export interface AuditEntryRow {
  seq: number;
  timestamp_ms: number;
  agent_id: string;
  task_id?: string | null;
  actor: string;
  event_type: string;
  summary_json: string;
  prev_hash: string;
  entry_hash: string;
}

export async function rpcCall<T = Record<string, unknown>>(
  conn: DaemonConnection,
  method: string,
  payload: Record<string, unknown> = {},
): Promise<T> {
  const res = await fetch(`http://${conn.addr}/rpc`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Authorization: `Bearer ${conn.token}`,
    },
    body: JSON.stringify({
      protocol_version: 1,
      message_id: crypto.randomUUID(),
      correlation_id: null,
      agent_id: "agent-root-01",
      task_id: null,
      timestamp_ms: Date.now(),
      kind: "request",
      method,
      timeout_ms: 90000,
      payload,
      error: null,
      event_id: null,
    }),
  });

  const data = (await res.json()) as {
    payload?: T;
    error?: { code: string; message: string } | null;
  };

  if (!res.ok || data.error) {
    throw new Error(data.error ? `${data.error.code}: ${data.error.message}` : `HTTP ${res.status}`);
  }
  return data.payload as T;
}

export function openEventStream(
  conn: DaemonConnection,
  sinceEventId: number,
  onEvent: (eventType: string, payload: Record<string, unknown>, eventId: number) => void,
): EventSource {
  const url = `http://${conn.addr}/events?since_event_id=${sinceEventId}&token=${encodeURIComponent(conn.token)}`;
  const source = new EventSource(url);

  for (const evType of [
    "brain_status_changed",
    "message_appended",
    "chat_delta",
    "chat_done",
    "chat_cancelled",
    "task_updated",
    "approval_requested",
    "approval_resolved",
    "tool_executed",
    "reminder_due",
    "reminder_missed",
    "view_transfigured",
    "view_action_recorded",
    "view_contracted",
    "skill_proposed",
    "skill_evaluated",
    "skill_promoted",
    "skill_rolled_back",
    "instance_propagated",
    "instance_terminated",
    "emergency_stop",
  ]) {
    source.addEventListener(evType, (e) => {
      const msg = e as MessageEvent<string>;
      const id = Number(msg.lastEventId || "0");
      try {
        onEvent(evType, JSON.parse(msg.data) as Record<string, unknown>, id);
      } catch {
        // Ignore malformed frame
      }
    });
  }

  return source;
}

export async function discoverTauriDaemon(): Promise<DaemonConnection | null> {
  const w = window as unknown as {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string) => Promise<DaemonConnection | null>;
    };
  };
  if (!w.__TAURI_INTERNALS__) {
    return null;
  }
  try {
    return await w.__TAURI_INTERNALS__.invoke("read_daemon_connection");
  } catch {
    return null;
  }
}
