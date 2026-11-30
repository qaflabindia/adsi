"""Canonical Python contract models & validators mirroring `contracts/*.schema.json`."""

from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum
from typing import Any


class ContractValidationError(ValueError):
    """Raised when a cross-layer payload violates its canonical schema or invariant."""


class BrainReadiness(str, Enum):
    DORMANT_NO_BRAIN = "dormant_no_brain"
    BRAIN_ACQUIRED = "brain_acquired"


class TriggerModel(str, Enum):
    SYNC = "sync"
    EVENT = "event"
    BATCH = "batch"
    CONTINUOUS = "continuous"


class AdaptationHorizon(str, Enum):
    STATELESS = "stateless"
    MEMORY = "memory"
    SELF_IMPROVING = "self_improving"


class ControlLocus(str, Enum):
    STATIC = "static"
    MIXED = "mixed"
    MODEL_DIRECTED = "model_directed"


class CognitionKind(str, Enum):
    LINEAR = "linear"
    REACTIVE = "reactive"
    PLAN_FIRST = "plan_first"
    REFLECTIVE = "reflective"
    BRANCHING = "branching"
    STOCHASTIC = "stochastic"
    UTILITY = "utility"


ALLOWED_L1 = {"tools", "code", "retrieval", "memory_io", "environment"}
ALLOWED_TOPOLOGIES = {
    "hierarchical",
    "pipeline",
    "hub_spoke",
    "peer",
    "graph",
    "blackboard",
    "swarm",
}
ALLOWED_L5 = {"pre_input", "in_loop", "post_output", "cross_cutting", "aggregation"}
ALLOWED_VIEW_KINDS = {
    "compact",
    "conversation",
    "task",
    "approval",
    "artefact",
    "focused_tool",
}
ALLOWED_COMPONENT_TYPES = {
    "text",
    "status",
    "key_value",
    "form_input",
    "table",
    "chart",
    "file_preview",
}
ALLOWED_IPC_METHODS = {
    None,
    "germinate",
    "get_brain_status",
    "configure_brain",
    "discover_environment",
    "submit_message",
    "propose_task",
    "authorise_task",
    "list_tasks",
    "get_task",
    "request_tool",
    "complete_model",
    "subscribe_events",
    "approve_action",
    "deny_action",
    "pause_task",
    "cancel_task",
    "reconcile_task",
    "revoke_grant",
    "get_artefact",
    "manage_schedule",
    "manage_memory",
    "reflect",
    "list_skills",
    "propose_skill",
    "evaluate_skill",
    "promote_skill",
    "rollback_skill",
    "invoke_skill",
    "render_view",
    "submit_view_action",
    "propose_propagation",
    "approve_propagation",
    "list_instances",
    "export_data",
    "emergency_stop",
}


@dataclass(slots=True)
class IpcEnvelope:
    protocol_version: int
    message_id: str
    kind: str
    payload: dict[str, Any]
    correlation_id: str | None = None
    agent_id: str | None = None
    task_id: str | None = None
    timestamp_ms: int | None = None
    method: str | None = None
    timeout_ms: int | None = None
    error: dict[str, Any] | None = None
    event_id: int | None = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "IpcEnvelope":
        if data.get("protocol_version") != 1:
            raise ContractValidationError("protocol_version must be 1")
        if data.get("kind") not in {"request", "response", "event", "error"}:
            raise ContractValidationError(f"invalid kind: {data.get('kind')}")
        if data.get("method") not in ALLOWED_IPC_METHODS:
            raise ContractValidationError(f"unknown method: {data.get('method')}")
        if not isinstance(data.get("payload"), dict):
            raise ContractValidationError("payload must be an object")
        return cls(
            protocol_version=data["protocol_version"],
            message_id=str(data["message_id"]),
            kind=data["kind"],
            payload=data["payload"],
            correlation_id=data.get("correlation_id"),
            agent_id=data.get("agent_id"),
            task_id=data.get("task_id"),
            timestamp_ms=data.get("timestamp_ms"),
            method=data.get("method"),
            timeout_ms=data.get("timeout_ms"),
            error=data.get("error"),
            event_id=data.get("event_id"),
        )


@dataclass(slots=True)
class AawdsProfile:
    schema_version: int
    agent_id: str
    revision: int
    envelope: dict[str, str]
    l1_capability_surface: list[str]
    l2_cognition: str | None
    l3_control_locus: str
    l4_coordination: dict[str, Any]
    l5_governance: list[str]
    dna_version: str | None = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "AawdsProfile":
        if data.get("schema_version") != 1:
            raise ContractValidationError("schema_version must be 1")
        l1 = data.get("l1_capability_surface", [])
        if not l1 or len(set(l1)) != len(l1) or not set(l1).issubset(ALLOWED_L1):
            raise ContractValidationError("invalid l1_capability_surface")
        l3 = data.get("l3_control_locus")
        l2 = data.get("l2_cognition")
        if l3 == "static" and l2 is not None:
            raise ContractValidationError("l2_cognition must be null when l3 is static")
        if l3 in {"mixed", "model_directed"} and l2 not in {c.value for c in CognitionKind}:
            raise ContractValidationError("invalid l2_cognition for non-static l3")
        l4 = data.get("l4_coordination", {})
        n = l4.get("cardinality", 0)
        topo = l4.get("topology")
        if n < 1:
            raise ContractValidationError("l4 cardinality must be >= 1")
        if n == 1 and topo is not None:
            raise ContractValidationError("topology must be null when cardinality == 1")
        if n > 1 and topo not in ALLOWED_TOPOLOGIES:
            raise ContractValidationError("invalid topology for cardinality > 1")
        l5 = data.get("l5_governance", [])
        if not set(l5).issubset(ALLOWED_L5):
            raise ContractValidationError("invalid l5_governance entry")
        return cls(
            schema_version=1,
            agent_id=str(data["agent_id"]),
            revision=int(data["revision"]),
            envelope=dict(data["envelope"]),
            l1_capability_surface=list(l1),
            l2_cognition=l2,
            l3_control_locus=l3,
            l4_coordination=dict(l4),
            l5_governance=list(l5),
            dna_version=data.get("dna_version"),
        )


@dataclass(slots=True)
class ViewSpec:
    schema_version: int
    view_id: str
    task_id: str
    kind: str
    title: str
    components: list[dict[str, Any]]
    actions: list[dict[str, Any]]
    contract_on_complete: bool = True

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "ViewSpec":
        if data.get("schema_version") != 1:
            raise ContractValidationError("view schema_version must be 1")
        if data.get("kind") not in ALLOWED_VIEW_KINDS:
            raise ContractValidationError(f"invalid view kind: {data.get('kind')}")
        components = data.get("components", [])
        if len(components) > 64:
            raise ContractValidationError("components exceeds 64-item limit")
        for comp in components:
            if comp.get("type") not in ALLOWED_COMPONENT_TYPES:
                raise ContractValidationError(f"forbidden component type: {comp.get('type')}")
        actions = data.get("actions", [])
        if len(actions) > 16:
            raise ContractValidationError("actions exceeds 16-item limit")
        return cls(
            schema_version=1,
            view_id=str(data["view_id"]),
            task_id=str(data["task_id"]),
            kind=data["kind"],
            title=str(data["title"]),
            components=list(components),
            actions=list(actions),
            contract_on_complete=bool(data.get("contract_on_complete", True)),
        )


@dataclass(slots=True)
class LineageRecord:
    schema_version: int
    agent_id: str
    parent_agent_id: str | None
    generation_depth: int
    max_depth: int
    can_propagate: bool
    inherited_packages: list[dict[str, str]]
    excluded_domains: list[str]
    approval_id: str
    created_at_ms: int
    lineage_budget_usd: float | None = None
    status: str = "active"
    extra: dict[str, Any] = field(default_factory=dict)

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "LineageRecord":
        if data.get("schema_version") != 1:
            raise ContractValidationError("lineage schema_version must be 1")
        depth = int(data["generation_depth"])
        max_depth = int(data["max_depth"])
        if depth > max_depth:
            raise ContractValidationError("generation_depth exceeds max_depth")
        excluded = set(data.get("excluded_domains", []))
        if data.get("parent_agent_id") is not None:
            if not {"credentials", "parent_private_memory"}.issubset(excluded):
                raise ContractValidationError(
                    "descendant lineage must exclude credentials and parent_private_memory"
                )
        return cls(
            schema_version=1,
            agent_id=str(data["agent_id"]),
            parent_agent_id=data.get("parent_agent_id"),
            generation_depth=depth,
            max_depth=max_depth,
            can_propagate=bool(data["can_propagate"]),
            inherited_packages=list(data.get("inherited_packages", [])),
            excluded_domains=list(excluded),
            approval_id=str(data["approval_id"]),
            created_at_ms=int(data["created_at_ms"]),
            lineage_budget_usd=data.get("lineage_budget_usd"),
            status=str(data.get("status", "active")),
        )
