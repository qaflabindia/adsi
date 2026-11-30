export type BrainReadiness = "dormant_no_brain" | "brain_acquired";

export type ViewKind =
  | "compact"
  | "conversation"
  | "task"
  | "approval"
  | "artefact"
  | "focused_tool";

export type WorkspaceTab =
  | "overview"
  | "dialogue"
  | "operations"
  | "transfigure"
  | "evolution"
  | "continuity"
  | "governance";

export type ComponentType =
  | "text"
  | "status"
  | "key_value"
  | "form_input"
  | "table"
  | "chart"
  | "file_preview";

export interface ViewComponent {
  id: string;
  type: ComponentType;
  label?: string | null;
  required?: boolean;
  input_type?: "text" | "number" | "select" | "checkbox" | "date" | null;
  options?: string[];
  data?: unknown;
}

export interface ViewAction {
  id: string;
  operation: string;
  label: string;
  requires_approval?: boolean;
}

export interface ViewSpec {
  schema_version: number;
  view_id: string;
  task_id: string;
  kind: ViewKind;
  title: string;
  contract_on_complete?: boolean;
  components: ViewComponent[];
  actions: ViewAction[];
}

export interface RuntimeStatus {
  agent_id: string;
  dna_version: string;
  dna_files_verified: number;
  brain_readiness: BrainReadiness;
  transmutation_unlocked: boolean;
  transfiguration_unlocked: boolean;
  executable_skills_enabled: boolean;
}

export interface BrainConfigSummary {
  provider: string;
  model: string;
  endpoint: string;
  keychain_account: string;
  verified_at_ms?: number | null;
}

export interface DnaDocument {
  filename: string;
  version: string;
  sha256: string;
  bytes: number;
  content: string;
}

export interface DiscoveryResult {
  runtime: RuntimeStatus;
  worker_discovery: {
    dna_version: string;
    dna_documents: string[];
    brain_ready: boolean;
    provider?: string | null;
    model?: string | null;
    workspace_entries: string[];
  };
  dna_manifest?: {
    dna_version: string;
    frameworks: { dsi: string; aawds: string; tagof: string };
    documents: DnaDocument[];
  };
}

export interface DiagnosticBubble {
  id: string;
  title: string;
  body: string;
  timestampMs: number;
}
