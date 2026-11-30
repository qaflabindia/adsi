<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import ApprovalPanel from "./lib/ApprovalPanel.svelte";
  import ArtefactPanel from "./lib/ArtefactPanel.svelte";
  import ContinuityPanel from "./lib/ContinuityPanel.svelte";
  import EvolutionPanel from "./lib/EvolutionPanel.svelte";
  import LineagePanel from "./lib/LineagePanel.svelte";
  import SchemaRenderer from "./lib/SchemaRenderer.svelte";
  import TaskPanel from "./lib/TaskPanel.svelte";
  import {
    discoverTauriDaemon,
    openEventStream,
    rpcCall,
    type ApprovalRow,
    type ArtifactRow,
    type ChatMessageRow,
    type DaemonConnection,
    type InstanceRow,
    type MemoryRow,
    type SandboxGateReport,
    type ScheduleRow,
    type SkillRow,
    type TaskRow,
  } from "./lib/daemonClient";
  import type { RuntimeStatus, ViewKind, ViewSpec } from "./types";

  let status: RuntimeStatus = {
    agent_id: "agent-root-01",
    dna_version: "0.1.0",
    dna_files_verified: 9,
    brain_readiness: "dormant_no_brain",
    transmutation_unlocked: false,
    transfiguration_unlocked: false,
    executable_skills_enabled: false,
  };

  let conn: DaemonConnection = { addr: "127.0.0.1:47100", token: "" };
  let connected = false;
  let errorBanner = "";

  let activeForm: ViewKind = "compact";
  let expanded = false;
  let showBrainSetup = false;

  let provider = "gemini";
  let model = "gemini-2.5-flash";
  let apiKey = "";

  let promptInput = "";
  let streaming = false;
  let streamingDraft = "";
  let messages: ChatMessageRow[] = [];
  let tasks: TaskRow[] = [];
  let pendingApprovals: ApprovalRow[] = [];
  let artifacts: ArtifactRow[] = [];
  let schedules: ScheduleRow[] = [];
  let memories: MemoryRow[] = [];
  let skills: SkillRow[] = [];
  let instances: InstanceRow[] = [];
  let sandboxReport: SandboxGateReport | null = null;
  let evolutionNote = "";
  let lineageNote = "";
  let showEvolution = false;
  let showLineage = false;
  let continuityNotice = "";
  let showContinuity = false;
  let selectedArtifactContent = "";
  let activeTransfiguredView: ViewSpec | null = null;
  let actorRole: "owner" | "read_only" = "owner";
  let lastEventId = 0;
  let eventSource: EventSource | null = null;

  const forms: { id: ViewKind; label: string }[] = [
    { id: "compact", label: "Compact" },
    { id: "conversation", label: "Conversation" },
    { id: "task", label: "Task" },
    { id: "approval", label: "Approval" },
    { id: "artefact", label: "Artefact" },
    { id: "focused_tool", label: "Focused" },
  ];

  $: readinessSpec = {
    schema_version: 1,
    view_id: "seed-readiness",
    task_id: "germination",
    kind: "compact",
    title:
      status.brain_readiness === "brain_acquired"
        ? "Seed Active — Brain Acquired"
        : "Seed Germinated — Brain Required",
    components: [
      {
        id: "dna-status",
        type: "key_value",
        data: {
          dna_version: status.dna_version,
          instructions_md_verified: status.dna_files_verified,
          transmutation: status.transmutation_unlocked ? "Unlocked" : "Locked (awaiting LLM API key)",
          transfiguration: status.transfiguration_unlocked ? "Unlocked" : "Locked (awaiting LLM API key)",
        },
      },
    ],
    actions: [],
  } satisfies ViewSpec;

  onMount(async () => {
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
      const res = await rpcCall<{ status: RuntimeStatus }>(conn, "get_brain_status");
      status = res.status;
      connected = true;
      await loadAllState();
      subscribe();
    } catch (err) {
      connected = false;
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function loadAllState(): Promise<void> {
    const [msgRes, listRes, artRes, schedRes, memRes, skillRes, instRes] = await Promise.all([
      rpcCall<{ messages: ChatMessageRow[] }>(conn, "get_task", { conversation_id: "conv-default" }),
      rpcCall<{ tasks: TaskRow[]; pending_approvals: ApprovalRow[] }>(conn, "list_tasks"),
      rpcCall<{ artifacts: ArtifactRow[] }>(conn, "get_artefact"),
      rpcCall<{ schedules: ScheduleRow[] }>(conn, "manage_schedule", { action: "list" }),
      rpcCall<{ records: MemoryRow[] }>(conn, "manage_memory", { action: "list" }),
      rpcCall<{ skills: SkillRow[] }>(conn, "list_skills", {}),
      rpcCall<{ instances: InstanceRow[] }>(conn, "list_instances", {}),
    ]);
    messages = msgRes.messages ?? [];
    tasks = listRes.tasks ?? [];
    pendingApprovals = listRes.pending_approvals ?? [];
    artifacts = artRes.artifacts ?? [];
    schedules = schedRes.schedules ?? [];
    memories = memRes.records ?? [];
    skills = skillRes.skills ?? [];
    instances = instRes.instances ?? [];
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
        if (msg) messages = [...messages, msg];
      } else if (
        evType === "task_updated" ||
        evType === "approval_requested" ||
        evType === "approval_resolved" ||
        evType === "tool_executed" ||
        evType === "reminder_due" ||
        evType === "reminder_missed" ||
        evType === "skill_proposed" ||
        evType === "skill_evaluated" ||
        evType === "skill_promoted" ||
        evType === "skill_rolled_back" ||
        evType === "instance_propagated" ||
        evType === "instance_terminated"
      ) {
        if (evType === "reminder_due") {
          continuityNotice = "Reminder due!";
        } else if (evType === "reminder_missed") {
          continuityNotice = "A scheduled reminder was missed while offline.";
        }
        void loadAllState();
      } else if (evType === "view_transfigured") {
        const viewRow = payload.view as { spec?: ViewSpec } | undefined;
        if (viewRow?.spec) {
          activeTransfiguredView = viewRow.spec;
          expanded = true;
          activeForm = "focused_tool";
        }
      } else if (evType === "view_contracted") {
        activeTransfiguredView = null;
        expanded = false;
        activeForm = "compact";
      } else if (evType === "emergency_stop") {
        streaming = false;
        errorBanner = "Emergency stop triggered (AGT-09).";
      }
    });
  }

  async function refreshStatus(): Promise<void> {
    const res = await rpcCall<{ status: RuntimeStatus }>(conn, "get_brain_status");
    status = res.status;
  }

  async function saveBrainKey(): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ status: RuntimeStatus }>(conn, "configure_brain", {
        provider,
        model,
        api_key: apiKey,
      });
      status = res.status;
      apiKey = "";
      showBrainSetup = false;
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function sendPrompt(): Promise<void> {
    if (!promptInput.trim() || !connected) return;
    const text = promptInput.trim();
    promptInput = "";
    expanded = true;
    activeForm = "conversation";
    streaming = true;
    streamingDraft = "";
    errorBanner = "";

    messages = [
      ...messages,
      {
        message_id: crypto.randomUUID(),
        conversation_id: "conv-default",
        role: "user",
        content: text,
        created_at_ms: Date.now(),
      },
    ];

    try {
      await rpcCall(conn, "submit_message", {
        conversation_id: "conv-default",
        content: text,
      });
    } catch (err) {
      streaming = false;
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function proposeTask(objective: string): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "propose_task", { objective, conversation_id: "conv-default" });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function authoriseTask(taskId: string): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "authorise_task", { task_id: taskId, grants: [] });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function cancelTask(taskId: string): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "cancel_task", { task_id: taskId });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function reconcileTask(taskId: string, resolution: "complete" | "retry" | "cancel"): Promise<void> {
    await rpcCall(conn, "reconcile_task", { task_id: taskId, resolution });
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
    continuityNotice = res.backup_disclosure ?? "Memory deleted.";
    await loadAllState();
  }

  async function createBackupSnapshot(): Promise<void> {
    const res = await rpcCall<{ backup_dir: string }>(conn, "export_data", { action: "backup" });
    continuityNotice = `Backup saved: ${res.backup_dir}`;
  }

  async function exportBundle(): Promise<void> {
    const res = await rpcCall<{ export_path: string }>(conn, "export_data", { action: "export" });
    continuityNotice = `Exported bundle: ${res.export_path}`;
  }

  async function transfigureIntent(intent: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ view: { spec: ViewSpec } }>(conn, "render_view", {
        intent,
        task_id: tasks[0]?.task_id ?? "task-ui",
      });
      activeTransfiguredView = res.view.spec;
      expanded = true;
      activeForm = "focused_tool";
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleViewAction(actionId: string, values: Record<string, string>): Promise<void> {
    if (!activeTransfiguredView) return;
    errorBanner = "";
    try {
      const res = await rpcCall<{ contracted?: boolean }>(conn, "submit_view_action", {
        view_id: activeTransfiguredView.view_id,
        action_id: actionId,
        values,
        actor_role: actorRole,
      });
      if (res.contracted) {
        activeTransfiguredView = null;
        expanded = false;
        activeForm = "compact";
      } else {
        continuityNotice = `Recorded view action '${actionId}' as ${actorRole}.`;
      }
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function decideApproval(approvalId: string, approved: boolean): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, approved ? "approve_action" : "deny_action", {
        approval_id: approvalId,
      });
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function inspectArtifact(artifactId: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ content?: string }>(conn, "get_artefact", {
        artifact_id: artifactId,
      });
      selectedArtifactContent = res.content ?? "(binary or empty artifact)";
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function checkSandboxGate(): Promise<void> {
    const res = await rpcCall<{ sandbox: SandboxGateReport }>(conn, "list_skills", {
      check_sandbox: true,
    });
    sandboxReport = res.sandbox;
  }

  async function proposeSkill(objective: string): Promise<void> {
    errorBanner = "";
    try {
      const res = await rpcCall<{ action: string; package: SkillRow }>(conn, "propose_skill", {
        objective,
        sample_input: {
          left_records: [{ id: "SKU-101" }],
          right_records: [{ id: "WHB-101" }],
        },
      });
      evolutionNote = `${res.action}: ${res.package.package_id}@${res.package.version}`;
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
    errorBanner = "";
    try {
      await rpcCall(conn, "promote_skill", { package_id: packageId, version });
      evolutionNote = `Promoted ${packageId}@${version}`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function rollbackSkill(packageId: string): Promise<void> {
    errorBanner = "";
    try {
      await rpcCall(conn, "rollback_skill", { package_id: packageId });
      evolutionNote = `Rolled back ${packageId}`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function stopStreaming(): Promise<void> {
    await rpcCall(conn, "cancel_task");
  }

  async function emergencyStop(): Promise<void> {
    await rpcCall(conn, "emergency_stop");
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
      lineageNote = `Provisioned descendant ${childId}`;
      await loadAllState();
    } catch (err) {
      errorBanner = err instanceof Error ? err.message : String(err);
    }
  }

  async function haltInstance(agentId: string): Promise<void> {
    await rpcCall(conn, "emergency_stop", { target_agent_id: agentId, recursive: true });
    lineageNote = `Halted ${agentId} subtree`;
    await loadAllState();
  }

  function toggleExpand(): void {
    expanded = !expanded;
    if (!expanded) {
      activeForm = "compact";
    } else if (activeForm === "compact") {
      activeForm = "conversation";
    }
  }

  function openApprovals(): void {
    expanded = true;
    activeForm = "approval";
  }
</script>

<main class="capsule" aria-label="Agent-DSI Compact Shell">
  <header class="capsule-bar">
    <div class="identity">
      <span class="dot" class:ready={status.brain_readiness === "brain_acquired"}></span>
      <strong>Agent-DSI</strong>
      <span class="meta">{status.agent_id} · DNA v{status.dna_version} ({status.dna_files_verified} .md)</span>
    </div>
    <div class="bar-controls">
      {#if pendingApprovals.length > 0}
        <button type="button" class="warn" on:click={openApprovals}>
          Approvals ({pendingApprovals.length})
        </button>
      {/if}
      <button type="button" on:click={() => (showEvolution = !showEvolution)}>
        Evolution
      </button>
      <button type="button" on:click={() => (showLineage = !showLineage)}>
        Lineage
      </button>
      <button type="button" on:click={() => (showContinuity = !showContinuity)}>
        History
      </button>
      <button type="button" on:click={() => (showBrainSetup = !showBrainSetup)}>
        {status.brain_readiness === "brain_acquired" ? "Brain" : "Set Brain Key"}
      </button>
      <button type="button" on:click={toggleExpand} aria-expanded={expanded}>
        {expanded ? "Contract" : "Expand"}
      </button>
      {#if connected}
        <button type="button" class="danger" on:click={emergencyStop}>Stop</button>
      {/if}
    </div>
  </header>

  {#if !connected}
    <div class="panel">
      <input type="text" bind:value={conn.addr} placeholder="127.0.0.1:47100" aria-label="Daemon address" />
      <input type="password" bind:value={conn.token} placeholder="Bearer token (daemon.token)" aria-label="Daemon token" />
      <button type="button" on:click={connectDaemon}>Connect</button>
    </div>
  {/if}

  {#if showBrainSetup}
    <form class="panel" on:submit|preventDefault={saveBrainKey}>
      <select bind:value={provider} aria-label="LLM Provider">
        <option value="gemini">Gemini</option>
        <option value="openai">OpenAI</option>
        <option value="anthropic">Anthropic</option>
        <option value="ollama">Ollama (Local)</option>
        <option value="mock_echo">Mock Echo (Test)</option>
      </select>
      <input type="text" bind:value={model} placeholder="Model ID" aria-label="Model ID" />
      <input type="password" bind:value={apiKey} placeholder="API Key (stored in Rust Keychain)" aria-label="API Key" />
      <button type="submit">Verify & Store</button>
    </form>
  {/if}

  {#if errorBanner}
    <div class="error" role="alert">{errorBanner}</div>
  {/if}

  <form class="prompt-row" on:submit|preventDefault={sendPrompt}>
    <input
      type="text"
      bind:value={promptInput}
      placeholder={status.brain_readiness === "dormant_no_brain"
        ? "Configure LLM API key in Keychain to unlock cognitive execution..."
        : "Ask Agent-DSI or assign a bounded objective..."}
      aria-label="Prompt input"
    />
    {#if streaming}
      <button type="button" on:click={stopStreaming}>Stop Stream</button>
    {:else}
      <button type="submit" disabled={!connected || status.brain_readiness === "dormant_no_brain"}>
        Send
      </button>
    {/if}
  </form>

  {#if expanded}
    <nav class="form-tabs" aria-label="Membrane view forms">
      {#each forms as f}
        <button
          type="button"
          class:active={activeForm === f.id}
          on:click={() => (activeForm = f.id)}
        >
          {f.label}
        </button>
      {/each}
    </nav>

    {#if activeForm === "conversation"}
      <section class="chat-log" aria-label="Conversation history">
        {#each messages as m (m.message_id)}
          <article class="msg" class:user={m.role === "user"}>
            <span class="role">{m.role}</span>
            <p>{m.content}</p>
          </article>
        {/each}
        {#if streaming && streamingDraft}
          <article class="msg">
            <span class="role">assistant (streaming)</span>
            <p>{streamingDraft}</p>
          </article>
        {/if}
      </section>
    {:else if activeForm === "task"}
      <TaskPanel
        {tasks}
        onPropose={proposeTask}
        onAuthorise={authoriseTask}
        onCancel={cancelTask}
        onReconcile={reconcileTask}
      />
    {:else if activeForm === "approval"}
      <ApprovalPanel approvals={pendingApprovals} onDecision={decideApproval} />
    {:else if activeForm === "artefact"}
      <ArtefactPanel
        {artifacts}
        selectedContent={selectedArtifactContent}
        onInspect={inspectArtifact}
      />
    {:else}
      <div class="panel">
        <button type="button" on:click={() => transfigureIntent("parameter_form")}>
          Param Form
        </button>
        <button type="button" on:click={() => transfigureIntent("inventory_exceptions")}>
          Inventory Workspace
        </button>
        <select bind:value={actorRole} aria-label="View action authority role">
          <option value="owner">Role: Owner</option>
          <option value="read_only">Role: Read-Only</option>
        </select>
      </div>
      <SchemaRenderer
        spec={activeTransfiguredView ?? readinessSpec}
        onAction={handleViewAction}
      />
    {/if}
  {/if}

  {#if showEvolution && connected}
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
    />
  {/if}

  {#if showLineage && connected}
    <LineagePanel
      {instances}
      brainUnlocked={status.transmutation_unlocked}
      note={lineageNote}
      onPropagate={propagateChild}
      onHalt={haltInstance}
    />
  {/if}

  {#if showContinuity && connected}
    <ContinuityPanel
      {schedules}
      {memories}
      infoNotice={continuityNotice}
      onCreateReminder={createReminder}
      onCancelSchedule={cancelSchedule}
      onReflect={runReflection}
      onCorrectMemory={correctMemory}
      onDeleteMemory={deleteMemory}
      onBackup={createBackupSnapshot}
      onExport={exportBundle}
    />
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    background: #020617;
    color: #e2e8f0;
  }
  .capsule {
    padding: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
    max-width: 720px;
    margin: 0 auto;
  }
  .capsule-bar,
  .bar-controls,
  .panel,
  .prompt-row {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    flex-wrap: wrap;
  }
  .capsule-bar {
    justify-content: space-between;
  }
  .identity {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
  }
  .meta {
    color: #94a3b8;
    font-size: 0.78rem;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #f59e0b;
  }
  .dot.ready {
    background: #22c55e;
  }
  input,
  select {
    padding: 0.4rem 0.55rem;
    border-radius: 6px;
    border: 1px solid #334155;
    background: #0f172a;
    color: #f8fafc;
  }
  .prompt-row input {
    flex: 1;
  }
  .form-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }
  .chat-log {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
    max-height: 360px;
    overflow-y: auto;
  }
  .msg {
    padding: 0.5rem 0.65rem;
    border-radius: 6px;
    background: #0f172a;
    border: 1px solid #1e293b;
  }
  .msg.user {
    border-color: #38bdf8;
  }
  .role {
    font-size: 0.7rem;
    text-transform: uppercase;
    color: #94a3b8;
  }
  .msg p {
    margin: 0.25rem 0 0;
    white-space: pre-wrap;
    font-size: 0.85rem;
  }
  .error {
    color: #fca5a5;
    font-size: 0.8rem;
  }
  :global(button) {
    padding: 0.35rem 0.65rem;
    border-radius: 6px;
    border: 1px solid #334155;
    background: #1e293b;
    color: #e2e8f0;
    cursor: pointer;
    font-size: 0.8rem;
  }
  button.active {
    border-color: #38bdf8;
    color: #38bdf8;
  }
  button.warn {
    border-color: #f59e0b;
    color: #fcd34d;
  }
  :global(button.danger) {
    border-color: #ef4444;
    color: #fca5a5;
  }
  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
