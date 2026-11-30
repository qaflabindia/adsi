<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import AdminSettingsModal from "./lib/AdminSettingsModal.svelte";
  import BrainModal from "./lib/BrainModal.svelte";
  import ContinuityPanel from "./lib/ContinuityPanel.svelte";
  import DialoguePanel from "./lib/DialoguePanel.svelte";
  import EvolutionPanel from "./lib/EvolutionPanel.svelte";
  import ExecutionPanel from "./lib/ExecutionPanel.svelte";
  import GovernancePanel from "./lib/GovernancePanel.svelte";
  import LeftRail from "./lib/LeftRail.svelte";
  import OverviewPanel from "./lib/OverviewPanel.svelte";
  import PairingVault from "./lib/PairingVault.svelte";
  import RightInspector from "./lib/RightInspector.svelte";
  import TransfigurePanel from "./lib/TransfigurePanel.svelte";
  import {
    discoverTauriDaemon,
    openEventStream,
    rpcCall,
    type ApprovalRow,
    type ArtifactRow,
    type AuditEntryRow,
    type BrainStatusResponse,
    type ChatMessageRow,
    type ConversationRow,
    type DaemonConnection,
    type GrantRow,
    type InstanceRow,
    type MemoryRow,
    type SandboxGateReport,
    type ScheduleRow,
    type SkillRow,
    type TaskRow,
    type TaskStepRow,
  } from "./lib/daemonClient";
  import type {
    BrainConfigSummary,
    DiagnosticBubble,
    DiscoveryResult,
    DnaDocument,
    RuntimeStatus,
    ViewSpec,
    WorkspaceTab,
  } from "./types";

  const SESSION_KEY = "dsi_daemon_session";
  const THEME_KEY = "dsi_theme";

  let theme: "dark" | "light" = "dark";
  let showLeftRail = true;
  let showRightInspector = true;
  let showAdminModal = false;
  let voiceSpeakEnabled = false;

  let status: RuntimeStatus = {
    agent_id: "agent-root-01",
    dna_version: "0.1.0",
    dna_files_verified: 9,
    brain_readiness: "dormant_no_brain",
    transmutation_unlocked: false,
    transfiguration_unlocked: false,
    executable_skills_enabled: false,
  };
  let brain: BrainConfigSummary | null = null;
  let totalUsageUsd = 0;
  let maxBudgetUsd = 10;
  let halted = false;
  let auditVerified = true;
  let auditCount = 0;

  let conn: DaemonConnection = { addr: "127.0.0.1:47100", token: "" };
  let connected = false;
  let errorBanner = "";
  let activeTab: WorkspaceTab = "dialogue";

  let showBrainModal = false;
  let savingBrain = false;
  let brainModalErr = "";

  let activeConvId = "conv-default";
  let conversations: ConversationRow[] = [];
  let messages: ChatMessageRow[] = [];
  let diagnostics: DiagnosticBubble[] = [];
  let streaming = false;
  let streamingDraft = "";

  let tasks: TaskRow[] = [];
  let selectedTaskId = "";
  let selectedSteps: TaskStepRow[] = [];
  let grants: GrantRow[] = [];
  let pendingApprovals: ApprovalRow[] = [];
  let artifacts: ArtifactRow[] = [];
  let selectedArtifactContent = "";

  let schedules: ScheduleRow[] = [];
  let memories: MemoryRow[] = [];
  let continuityNotice = "";

  let skills: SkillRow[] = [];
  let sandboxReport: SandboxGateReport | null = null;
  let evolutionNote = "";

  let activeView: ViewSpec | null = null;
  let actorRole: "owner" | "read_only" = "owner";

  let discovery: DiscoveryResult | null = null;
  let dnaDocuments: DnaDocument[] = [];
  let auditLog: AuditEntryRow[] = [];
  let instances: InstanceRow[] = [];
  let lineageNote = "";

  let lastEventId = 0;
  let eventSource: EventSource | null = null;

  $: emblemState = halted
    ? ("halted" as const)
    : streaming
      ? ("streaming" as const)
      : status.brain_readiness === "brain_acquired"
        ? ("ready" as const)
        : ("dormant" as const);

  $: activeConvTitle =
    conversations.find((c) => c.conversation_id === activeConvId)?.title ?? "Primary Session";

  function applyTheme(next: "dark" | "light"): void {
    theme = next;
    document.documentElement.classList.toggle("dark", next === "dark");
    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem(THEME_KEY, next);
    } catch {
      // Ignore storage errors
    }
  }

  function toggleTheme(): void {
    applyTheme(theme === "dark" ? "light" : "dark");
  }

  function speakText(text: string): void {
    if (typeof window === "undefined" || !("speechSynthesis" in window)) return;
    window.speechSynthesis.cancel();
    const u = new SpeechSynthesisUtterance(text);
    u.rate = 1.02;
    window.speechSynthesis.speak(u);
  }

  onMount(async () => {
    if (window.innerWidth < 1280) {
      showLeftRail = false;
      showRightInspector = false;
    }
    try {
      const savedTheme = localStorage.getItem(THEME_KEY);
      if (savedTheme === "light" || savedTheme === "dark") {
        applyTheme(savedTheme);
      } else {
        applyTheme(document.documentElement.classList.contains("dark") ? "dark" : "light");
      }
      if (window.location.host && window.location.protocol.startsWith("http")) {
        conn = { ...conn, addr: window.location.host };
      }
      const hashMatch = window.location.hash.match(/token=([^&]+)/);
      if (hashMatch && hashMatch[1]) {
        conn = { ...conn, token: decodeURIComponent(hashMatch[1]) };
        window.history.replaceState(null, "", window.location.pathname);
        await connectDaemon();
        return;
      }
      const savedSess = sessionStorage.getItem(SESSION_KEY);
      if (savedSess) {
        const parsed = JSON.parse(savedSess) as DaemonConnection;
        if (parsed.addr && parsed.token) {
          conn = parsed;
          await connectDaemon();
          return;
        }
      }
    } catch {
      // Ignore parse errors
    }

    const auto = await discoverTauriDaemon();
    if (auto) {
      conn = auto;
      await connectDaemon();
    }
  });

  onDestroy(() => {
    eventSource?.close();
  });

  async function connectDaemon(): Promise<void> {
    errorBanner = "";
    try {
      await refreshStatus();
      connected = true;
      try {
        sessionStorage.setItem(SESSION_KEY, JSON.stringify(conn));
      } catch {
        // Ignore storage error
      }
      await Promise.all([loadAllState(), runDiscovery()]);
      subscribe();
    } catch (err) {
      connected = false;
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function refreshStatus(): Promise<void> {
    const res = await rpcCall<BrainStatusResponse>(conn, "get_brain_status");
    status = res.status;
    brain = res.brain ?? null;
    totalUsageUsd = res.total_usage_usd ?? 0;
    maxBudgetUsd = res.budgets?.max_total_usd ?? 10;
    halted = Boolean(res.halted);
    auditVerified = res.audit_verified ?? true;
    auditCount = res.audit_entries_verified ?? 0;
  }

  async function loadAllState(): Promise<void> {
    const [msgRes, listRes, artRes, schedRes, memRes, skillRes, instRes, evRes] = await Promise.all([
      rpcCall<{ messages: ChatMessageRow[] }>(conn, "get_task", { conversation_id: activeConvId }),
      rpcCall<{
        conversations: ConversationRow[];
        tasks: TaskRow[];
        pending_approvals: ApprovalRow[];
        grants: GrantRow[];
      }>(conn, "list_tasks"),
      rpcCall<{ artifacts: ArtifactRow[] }>(conn, "get_artefact"),
      rpcCall<{ schedules: ScheduleRow[] }>(conn, "manage_schedule", { action: "list" }),
      rpcCall<{ records: MemoryRow[] }>(conn, "manage_memory", { action: "list" }),
      rpcCall<{ skills: SkillRow[] }>(conn, "list_skills", {}),
      rpcCall<{ instances: InstanceRow[] }>(conn, "list_instances", {}),
      rpcCall<{ audit_log: AuditEntryRow[]; audit_verified?: boolean; audit_entries_verified?: number }>(
        conn,
        "subscribe_events",
        { since_event_id: 0 },
      ),
    ]);
    messages = msgRes.messages ?? [];
    conversations = listRes.conversations ?? [];
    tasks = listRes.tasks ?? [];
    pendingApprovals = listRes.pending_approvals ?? [];
    grants = listRes.grants ?? [];
    artifacts = artRes.artifacts ?? [];
    schedules = schedRes.schedules ?? [];
    memories = memRes.records ?? [];
    skills = skillRes.skills ?? [];
    instances = instRes.instances ?? [];
    auditLog = evRes.audit_log ?? [];
    if (typeof evRes.audit_verified === "boolean") auditVerified = evRes.audit_verified;
    if (typeof evRes.audit_entries_verified === "number") auditCount = evRes.audit_entries_verified;

    if (!selectedTaskId && tasks.length > 0) {
      await selectTask(tasks[0].task_id);
    } else if (selectedTaskId) {
      await selectTask(selectedTaskId);
    }
  }

  async function runDiscovery(): Promise<void> {
    try {
      const res = await rpcCall<DiscoveryResult>(conn, "discover_environment", {});
      discovery = res;
      dnaDocuments = res.dna_manifest?.documents ?? [];
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function runChatDiagnostic(kind: "nutrients" | "dna" | "sandbox"): Promise<void> {
    errorBanner = "";
    try {
      if (kind === "nutrients") {
        await runDiscovery();
        const ws = discovery?.worker_discovery.workspace_entries ?? [];
        diagnostics = [
          ...diagnostics,
          {
            id: crypto.randomUUID(),
            title: "Environment Nutrients",
            body: `Agent: ${status.agent_id}\nFrameworks: DSI ${discovery?.dna_manifest?.frameworks.dsi ?? "0.1"} · AAWDS ${discovery?.dna_manifest?.frameworks.aawds ?? "0.2"}\nWorkspace entries (${ws.length}): ${ws.length ? ws.join(", ") : "(clean isolated workspace)"}`,
            timestampMs: Date.now(),
          },
        ];
      } else if (kind === "dna") {
        await runDiscovery();
        const lines = dnaDocuments.map((d) => `✓ ${d.filename} (${d.bytes} B) sha256:${d.sha256.slice(0, 14)}…`);
        diagnostics = [
          ...diagnostics,
          {
            id: crypto.randomUUID(),
            title: `Digital DNA Seal (${dnaDocuments.length} .md verified)`,
            body: lines.join("\n"),
            timestampMs: Date.now(),
          },
        ];
      } else {
        await checkSandboxGate();
        diagnostics = [
          ...diagnostics,
          {
            id: crypto.randomUUID(),
            title: "OS Sandbox Gate Probe",
            body: `Mechanism: ${sandboxReport?.mechanism ?? "seatbelt"}\nResult: ${sandboxReport?.passed ? "PASS" : "DISABLED"}\nNotes: ${sandboxReport?.notes ?? ""}`,
            timestampMs: Date.now(),
          },
        ];
      }
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  function subscribe(): void {
    eventSource?.close();
    eventSource = openEventStream(conn, lastEventId, (evType, payload, id) => {
      if (id > lastEventId) lastEventId = id;
      if (evType === "brain_status_changed") {
        void refreshStatus();
      } else if (evType === "chat_delta") {
        streaming = true;
        streamingDraft += String(payload.delta ?? "");
      } else if (evType === "chat_done" || evType === "chat_cancelled") {
        streaming = false;
        streamingDraft = "";
        const msg = payload.message as ChatMessageRow | undefined;
        if (msg) {
          messages = [...messages, msg];
          if (voiceSpeakEnabled && evType === "chat_done") speakText(msg.content);
        }
        void refreshStatus();
        void loadAllState();
      } else if (evType === "view_transfigured") {
        const viewRow = payload.view as { spec?: ViewSpec } | undefined;
        if (viewRow?.spec) {
          activeView = viewRow.spec;
          activeTab = "transfigure";
        }
      } else if (evType === "view_contracted") {
        activeView = null;
      } else if (evType === "emergency_stop") {
        streaming = false;
        void refreshStatus();
        void loadAllState();
      } else {
        if (evType === "reminder_due") continuityNotice = "Scheduled reminder due.";
        if (evType === "reminder_missed") continuityNotice = "A scheduled reminder fired while offline.";
        void refreshStatus();
        void loadAllState();
      }
    });
  }

  async function saveBrainKey(cfg: {
    provider: string;
    model: string;
    api_key: string;
    endpoint?: string;
  }): Promise<void> {
    savingBrain = true;
    brainModalErr = "";
    try {
      const res = await rpcCall<BrainStatusResponse>(conn, "configure_brain", cfg);
      status = res.status;
      brain = res.brain ?? null;
      halted = Boolean(res.halted);
      showBrainModal = false;
      await runDiscovery();
    } catch (err) {
      brainModalErr = err instanceof Error ? err.message : String(err);
    } finally {
      savingBrain = false;
    }
  }

  async function handleChatSend(text: string, mode: "chat" | "task" | "transfigure"): Promise<void> {
    if (mode === "task") {
      await proposeTask(text);
      diagnostics = [
        ...diagnostics,
        {
          id: crypto.randomUUID(),
          title: "Job Proposed & Decomposed",
          body: `Objective "${text}" queued in Orchestrated Jobs. Review grants and authorise in the right inspector or Jobs & Tools tab.`,
          timestampMs: Date.now(),
        },
      ];
      return;
    }
    if (mode === "transfigure") {
      await renderTransfiguredView(text);
      activeTab = "transfigure";
      return;
    }
    errorBanner = "";
    streaming = true;
    streamingDraft = "";
    messages = [
      ...messages,
      {
        message_id: crypto.randomUUID(),
        conversation_id: activeConvId,
        role: "user",
        content: text,
        created_at_ms: Date.now(),
      },
    ];
    try {
      await rpcCall(conn, "submit_message", { conversation_id: activeConvId, content: text });
    } catch (err) {
      streaming = false;
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function selectConversation(convId: string): Promise<void> {
    activeConvId = convId;
    activeTab = "dialogue";
    const res = await rpcCall<{ messages: ChatMessageRow[] }>(conn, "get_task", {
      conversation_id: convId,
    });
    messages = res.messages ?? [];
  }

  function createNewConversation(): void {
    activeConvId = `conv-${Date.now().toString(36)}`;
    messages = [];
    diagnostics = [];
    activeTab = "dialogue";
  }

  async function selectTask(taskId: string): Promise<void> {
    selectedTaskId = taskId;
    try {
      const res = await rpcCall<{ steps: TaskStepRow[] }>(conn, "get_task", { task_id: taskId });
      selectedSteps = res.steps ?? [];
    } catch {
      selectedSteps = [];
    }
  }

  async function proposeTask(objective: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ task: TaskRow }>(conn, "propose_task", {
        objective,
        conversation_id: activeConvId,
      });
      if (res.task?.task_id) selectedTaskId = res.task.task_id;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function authoriseTask(taskId: string, caps: string[]): Promise<void> {
    errorBanner = "";
    try {
      const grantPayloads = caps.map((cap) => ({
        capability: cap,
        scope: "*",
        reversibility: cap === "fs.write" ? "irreversible" : "reversible",
      }));
      await rpcCall(conn, "authorise_task", { task_id: taskId, grants: grantPayloads });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function cancelTask(taskId: string): Promise<void> {
    await rpcCall(conn, "cancel_task", { task_id: taskId });
    await loadAllState();
  }

  async function completeTask(taskId: string): Promise<void> {
    await rpcCall(conn, "pause_task", { task_id: taskId, action: "complete" });
    await loadAllState();
  }

  async function reconcileTask(taskId: string, resolution: "complete" | "retry" | "cancel"): Promise<void> {
    await rpcCall(conn, "reconcile_task", { task_id: taskId, resolution });
    await loadAllState();
  }

  async function revokeGrant(grantId: string): Promise<void> {
    await rpcCall(conn, "revoke_grant", { grant_id: grantId });
    await loadAllState();
  }

  async function invokeTool(taskId: string, tool: string, args: Record<string, unknown>): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "request_tool", { task_id: taskId, tool, args });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function decideApproval(approvalId: string, approved: boolean): Promise<void> {
    await rpcCall(conn, approved ? "approve_action" : "deny_action", { approval_id: approvalId });
    await loadAllState();
  }

  async function inspectArtifact(artifactId: string): Promise<void> {
    const res = await rpcCall<{ content?: string }>(conn, "get_artefact", { artifact_id: artifactId });
    selectedArtifactContent = res.content ?? "(binary or empty artefact)";
  }

  async function renderTransfiguredView(intent: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ view: { spec: ViewSpec } }>(conn, "render_view", {
        intent,
        task_id: selectedTaskId || tasks[0]?.task_id || "task-ui",
      });
      activeView = res.view.spec;
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleViewAction(actionId: string, values: Record<string, string>): Promise<void> {
    if (!activeView) return;
    errorBanner = "";
    try {
      const res = await rpcCall<{ contracted?: boolean }>(conn, "submit_view_action", {
        view_id: activeView.view_id,
        action_id: actionId,
        values,
        actor_role: actorRole,
      });
      if (res.contracted) activeView = null;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function contractActiveView(): Promise<void> {
    if (!activeView) return;
    await rpcCall(conn, "render_view", { action: "contract", view_id: activeView.view_id });
    activeView = null;
  }

  async function checkSandboxGate(): Promise<void> {
    const res = await rpcCall<{ sandbox?: SandboxGateReport }>(conn, "list_skills", { check_sandbox: true });
    sandboxReport = res.sandbox ?? null;
  }

  async function proposeSkill(objective: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ action: string; package: SkillRow }>(conn, "propose_skill", { objective });
      evolutionNote =
        res.action === "reused_existing"
          ? `Reused active package ${res.package.package_id}@${res.package.version}`
          : `Candidate ${res.package.package_id}@${res.package.version} staged`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function evaluateSkill(packageId: string, version: string, suiteId: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ report: { passed: boolean; cases_passed: number; cases_total: number } }>(
        conn,
        "evaluate_skill",
        { package_id: packageId, version, suite_id: suiteId },
      );
      evolutionNote = `Evaluation ${res.report.passed ? "PASSED" : "QUARANTINED"} (${res.report.cases_passed}/${res.report.cases_total})`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function promoteSkill(packageId: string, version: string): Promise<void> {
    await rpcCall(conn, "promote_skill", { package_id: packageId, version });
    evolutionNote = `Promoted ${packageId}@${version}`;
    await loadAllState();
  }

  async function rollbackSkill(packageId: string): Promise<void> {
    await rpcCall(conn, "rollback_skill", { package_id: packageId });
    evolutionNote = `Rolled back ${packageId}`;
    await loadAllState();
  }

  async function createReminder(label: string, delaySec: number): Promise<void> {
    await rpcCall(conn, "manage_schedule", {
      action: "create",
      label,
      next_run_ms: Date.now() + delaySec * 1000,
    });
    await loadAllState();
  }

  async function cancelSchedule(scheduleId: string): Promise<void> {
    await rpcCall(conn, "manage_schedule", { action: "cancel", schedule_id: scheduleId });
    await loadAllState();
  }

  async function runReflection(): Promise<void> {
    const res = await rpcCall<{ stored_hypotheses: unknown[] }>(conn, "reflect");
    continuityNotice = `Reflection stored ${res.stored_hypotheses?.length ?? 0} hypotheses.`;
    await loadAllState();
  }

  async function correctMemory(memoryId: string, content: string): Promise<void> {
    await rpcCall(conn, "manage_memory", { action: "correct", memory_id: memoryId, content });
    await loadAllState();
  }

  async function deleteMemory(memoryId: string): Promise<void> {
    const res = await rpcCall<{ backup_disclosure?: string }>(conn, "manage_memory", {
      action: "delete",
      memory_id: memoryId,
    });
    continuityNotice = res.backup_disclosure ?? "Memory record deleted.";
    await loadAllState();
  }

  async function createBackupSnapshot(): Promise<void> {
    const res = await rpcCall<{ backup_dir: string }>(conn, "export_data", { action: "backup" });
    continuityNotice = `Snapshot archived at ${res.backup_dir}`;
  }

  async function exportBundle(): Promise<void> {
    const res = await rpcCall<{ export_path: string }>(conn, "export_data", { action: "export" });
    continuityNotice = `Portable export created at ${res.export_path}`;
  }

  async function propagateChild(childId: string, budgetUsd: number): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "approve_propagation", {
        child_agent_id: childId,
        budget_usd: budgetUsd,
        can_propagate: true,
        inherited_packages: skills.filter((s) => s.lifecycle_state === "active").map((s) => s.package_id),
      });
      lineageNote = `Provisioned isolated descendant ${childId}`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function haltSubtree(agentId: string): Promise<void> {
    await rpcCall(conn, "emergency_stop", { target_agent_id: agentId, recursive: true });
    lineageNote = `Halted ${agentId} subtree`;
    await loadAllState();
  }

  async function triggerEmergencyHalt(): Promise<void> {
    await rpcCall(conn, "emergency_stop", {});
    await refreshStatus();
  }

  async function resumeFromHalt(): Promise<void> {
    await rpcCall(conn, "emergency_stop", { action: "resume" });
    await refreshStatus();
  }
</script>

{#if !connected}
  <PairingVault bind:conn {errorBanner} {theme} onConnect={connectDaemon} onToggleTheme={toggleTheme} />
{:else}
  <div class="h-screen overflow-hidden dsi-canvas-bg text-slate-900 dark:text-[#f3f4f8] flex relative">
    {#if showLeftRail}
      <div
        class="fixed inset-0 z-30 bg-black/40 backdrop-blur-xs xl:hidden"
        on:click={() => (showLeftRail = false)}
        aria-hidden="true"
      ></div>
      <div class="fixed inset-y-0 left-0 z-40 xl:static xl:z-auto h-full">
        <LeftRail
          {status}
          {brain}
          {activeTab}
          {activeConvId}
          {conversations}
          pendingApprovalCount={pendingApprovals.length}
          taskCount={tasks.length}
          artifactCount={artifacts.length}
          skillCount={skills.length}
          instanceCount={instances.length}
          {emblemState}
          onSelectTab={(tab) => { activeTab = tab; if (window.innerWidth < 1280) showLeftRail = false; }}
          onSelectConversation={async (cid) => { await selectConversation(cid); if (window.innerWidth < 1280) showLeftRail = false; }}
          onNewChat={() => { createNewConversation(); if (window.innerWidth < 1280) showLeftRail = false; }}
          onOpenAdmin={() => (showAdminModal = true)}
          onOpenBrain={() => (showBrainModal = true)}
        />
      </div>
    {/if}

    <div class="flex-1 min-w-0 flex flex-col h-full">
      <header class="h-12 shrink-0 px-4 border-b dsi-hairline dsi-glass flex items-center justify-between gap-2">
        <div class="flex items-center gap-2 min-w-0">
          <button
            type="button"
            on:click={() => {
              showLeftRail = !showLeftRail;
              if (showLeftRail && window.innerWidth < 1280) showRightInspector = false;
            }}
            aria-label="Toggle history sidebar"
            class="rounded-lg border dsi-hairline px-2 py-1 text-xs text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
          >
            ☰
          </button>
          <button
            type="button"
            on:click={() => (activeTab = "dialogue")}
            class="text-xs sm:text-sm font-semibold tracking-tight truncate hover:underline"
          >
            {activeTab === "dialogue" ? activeConvTitle : activeTab.charAt(0).toUpperCase() + activeTab.slice(1)}
          </button>
          <span class="hidden sm:inline-block rounded-full border dsi-hairline dsi-card-subtle px-2 py-0.5 text-[10px] font-mono text-slate-500 dark:text-slate-400">
            {status.dna_files_verified} .md Sealed
          </span>
        </div>

        <div class="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            on:click={toggleTheme}
            aria-label="Toggle light or dark theme"
            class="rounded-lg border dsi-hairline px-2.5 py-1 text-[11px] font-medium text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
          >
            {theme === "dark" ? "☀ Light" : "☾ Dark"}
          </button>
          {#if halted}
            <button
              type="button"
              on:click={resumeFromHalt}
              class="rounded-lg bg-emerald-600 px-2.5 py-1 text-[11px] font-semibold text-white"
            >
              Resume
            </button>
          {:else}
            <button
              type="button"
              on:click={triggerEmergencyHalt}
              class="rounded-lg border border-rose-500/40 bg-rose-500/10 px-2.5 py-1 text-[11px] font-semibold text-rose-700 dark:text-rose-300"
            >
              Halt
            </button>
          {/if}
          <button
            type="button"
            on:click={() => {
              showRightInspector = !showRightInspector;
              if (showRightInspector && window.innerWidth < 1280) showLeftRail = false;
            }}
            aria-label="Toggle environment and jobs inspector"
            class="rounded-lg border dsi-hairline px-2 py-1 text-xs text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
          >
            ◫
          </button>
        </div>
      </header>

      {#if errorBanner}
        <div role="alert" class="mx-4 mt-3 rounded-xl border border-rose-500/40 bg-rose-500/12 px-3.5 py-2 flex items-center justify-between gap-2 text-xs text-rose-800 dark:text-rose-200">
          <span class="min-w-0 break-words">{errorBanner}</span>
          <button type="button" on:click={() => (errorBanner = "")} class="underline text-[11px] shrink-0">Dismiss</button>
        </div>
      {/if}

      <div class="flex-1 min-h-0 min-w-0 overflow-hidden">
        {#if activeTab === "dialogue"}
          <DialoguePanel
            {status}
            {brain}
            {messages}
            {diagnostics}
            {pendingApprovals}
            {halted}
            {streaming}
            {streamingDraft}
            onSend={handleChatSend}
            onStopStream={() => rpcCall(conn, "cancel_task")}
            onOpenBrainModal={() => (showBrainModal = true)}
            onRunDiagnostic={runChatDiagnostic}
            onDecision={decideApproval}
            onSpeakText={speakText}
          />
        {:else}
          <div class="h-full overflow-y-auto overflow-x-hidden p-4 sm:p-6 @container">
            <div class="max-w-4xl mx-auto min-w-0">
              {#if activeTab === "overview"}
                <OverviewPanel
                  {status}
                  {brain}
                  {totalUsageUsd}
                  {maxBudgetUsd}
                  {auditVerified}
                  {auditCount}
                  taskCount={tasks.length}
                  skillCount={skills.length}
                  instanceCount={instances.length}
                  {discovery}
                  discovering={false}
                  onDiscover={runDiscovery}
                  onOpenBrainModal={() => (showBrainModal = true)}
                  onNavigate={(tab) => (activeTab = tab)}
                  onQuickObjective={async (obj) => { await proposeTask(obj); activeTab = "operations"; }}
                />
              {:else if activeTab === "operations"}
                <ExecutionPanel
                  {tasks}
                  approvals={pendingApprovals}
                  {grants}
                  {artifacts}
                  {selectedTaskId}
                  {selectedSteps}
                  {selectedArtifactContent}
                  onSelectTask={selectTask}
                  onPropose={proposeTask}
                  onAuthorise={authoriseTask}
                  onCancel={cancelTask}
                  onComplete={completeTask}
                  onReconcile={reconcileTask}
                  onDecision={decideApproval}
                  onRevokeGrant={revokeGrant}
                  onInvokeTool={invokeTool}
                  onInspectArtifact={inspectArtifact}
                />
              {:else if activeTab === "transfigure"}
                <TransfigurePanel
                  brainUnlocked={status.transfiguration_unlocked}
                  {activeView}
                  bind:actorRole
                  onRenderIntent={renderTransfiguredView}
                  onAction={handleViewAction}
                  onContract={contractActiveView}
                  onOpenBrainModal={() => (showBrainModal = true)}
                />
              {:else if activeTab === "evolution"}
                <EvolutionPanel
                  {skills}
                  sandbox={sandboxReport}
                  brainUnlocked={status.transmutation_unlocked}
                  statusNote={evolutionNote}
                  onCheckSandbox={checkSandboxGate}
                  onProposeSkill={proposeSkill}
                  onEvaluateSkill={evaluateSkill}
                  onPromoteSkill={promoteSkill}
                  onRollbackSkill={rollbackSkill}
                  onOpenBrainModal={() => (showBrainModal = true)}
                />
              {:else if activeTab === "continuity"}
                <ContinuityPanel
                  {schedules}
                  {memories}
                  infoNotice={continuityNotice}
                  brainReady={status.brain_readiness === "brain_acquired"}
                  onCreateReminder={createReminder}
                  onCancelSchedule={cancelSchedule}
                  onReflect={runReflection}
                  onCorrectMemory={correctMemory}
                  onDeleteMemory={deleteMemory}
                  onBackup={createBackupSnapshot}
                  onExport={exportBundle}
                />
              {:else if activeTab === "governance"}
                <GovernancePanel
                  {dnaDocuments}
                  {auditLog}
                  {auditVerified}
                  {instances}
                  brainUnlocked={status.transmutation_unlocked}
                  {lineageNote}
                  onRefreshGovernance={async () => { await Promise.all([runDiscovery(), loadAllState(), refreshStatus()]); }}
                  onPropagate={propagateChild}
                  onHalt={haltSubtree}
                />
              {/if}
            </div>
          </div>
        {/if}
      </div>
    </div>

    {#if showRightInspector}
      <div
        class="fixed inset-0 z-30 bg-black/40 backdrop-blur-xs xl:hidden"
        on:click={() => (showRightInspector = false)}
        aria-hidden="true"
      ></div>
      <div class="fixed inset-y-0 right-0 z-40 xl:static xl:z-auto h-full">
        <RightInspector
          {status}
          {brain}
          {discovery}
          {tasks}
          {skills}
          {grants}
          {artifacts}
          {schedules}
          {instances}
          {activeView}
          {totalUsageUsd}
          {maxBudgetUsd}
          {auditCount}
          {auditVerified}
          {voiceSpeakEnabled}
          onToggleVoiceSpeak={() => (voiceSpeakEnabled = !voiceSpeakEnabled)}
          onNavigate={(tab) => { activeTab = tab; if (window.innerWidth < 1280) showRightInspector = false; }}
          onOpenBrain={() => (showBrainModal = true)}
          onOpenAdmin={() => (showAdminModal = true)}
          onDiscover={runDiscovery}
          onSelectTaskAndOpen={async (tid) => { await selectTask(tid); activeTab = "operations"; if (window.innerWidth < 1280) showRightInspector = false; }}
          onAuthoriseQuick={async (tid) => { await authoriseTask(tid, ["fs.list", "fs.read", "calc"]); }}
        />
      </div>
    {/if}

    <BrainModal
      open={showBrainModal}
      currentBrain={brain}
      saving={savingBrain}
      errorMsg={brainModalErr}
      onClose={() => (showBrainModal = false)}
      onSave={saveBrainKey}
    />

    <AdminSettingsModal
      open={showAdminModal}
      {theme}
      {status}
      {brain}
      {halted}
      {auditVerified}
      {auditCount}
      {totalUsageUsd}
      {maxBudgetUsd}
      {voiceSpeakEnabled}
      onClose={() => (showAdminModal = false)}
      onToggleTheme={toggleTheme}
      onToggleVoiceSpeak={() => (voiceSpeakEnabled = !voiceSpeakEnabled)}
      onOpenBrainModal={() => (showBrainModal = true)}
      onDiscover={runDiscovery}
      onBackup={createBackupSnapshot}
      onExport={exportBundle}
      onHalt={triggerEmergencyHalt}
      onResume={resumeFromHalt}
    />
  </div>
{/if}
