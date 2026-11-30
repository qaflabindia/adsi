"""Isolated Python cognitive worker entry point (Strategy Layer)."""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any

from agent_dsi.capability.generation import synthesize_declarative_candidate
from agent_dsi.cognition.discover import discover_nutrients
from agent_dsi.cognition.plan import propose_task_plan
from agent_dsi.cognition.reason import build_reasoning_context
from agent_dsi.cognition.reflect import reflect_on_history
from agent_dsi.cognition.understand import load_dna_instructions, require_brain_for_growth
from agent_dsi.propagation.inheritance_proposal import propose_descendant_spec
from agent_dsi.protocol import BrainReadiness, IpcEnvelope
from agent_dsi.transfiguration.interface_generator import generate_view_spec


def worker_bootstrap(spec_dir: Path, brain_ready: bool) -> dict[str, object]:
    """Verify `.md` developmental instructions and report cognitive readiness."""
    dna = load_dna_instructions(spec_dir)
    readiness = (
        BrainReadiness.BRAIN_ACQUIRED if brain_ready else BrainReadiness.DORMANT_NO_BRAIN
    )
    can_transmute = False
    can_transfigure = False
    if readiness == BrainReadiness.BRAIN_ACQUIRED:
        require_brain_for_growth(readiness, "transmutation")
        require_brain_for_growth(readiness, "transfiguration")
        can_transmute = True
        can_transfigure = True

    return {
        "dna_version": dna.dna_version,
        "instructions_loaded": sorted(dna.documents.keys()),
        "brain_readiness": readiness.value,
        "can_transmute": can_transmute,
        "can_transfigure": can_transfigure,
    }


def handle_stdio_request(spec_dir: Path, line: str) -> dict[str, Any]:
    """Handle one bounded JSON-RPC `IpcEnvelope` request over stdin/stdout."""
    req = IpcEnvelope.from_dict(json.loads(line))
    try:
        if req.method == "discover_environment":
            result = discover_nutrients(spec_dir, req.payload)
        elif req.method == "submit_message":
            result = build_reasoning_context(spec_dir, req.payload)
        elif req.method == "propose_task":
            result = propose_task_plan(spec_dir, req.payload)
        elif req.method == "reflect":
            result = reflect_on_history(spec_dir, req.payload)
        elif req.method == "render_view":
            result = generate_view_spec(spec_dir, req.payload)
        elif req.method == "propose_skill":
            result = synthesize_declarative_candidate(spec_dir, req.payload)
        elif req.method == "propose_propagation":
            result = propose_descendant_spec(spec_dir, req.payload)
        else:
            return {
                "protocol_version": 1,
                "message_id": req.message_id + "-err",
                "correlation_id": req.message_id,
                "agent_id": req.agent_id,
                "task_id": req.task_id,
                "kind": "error",
                "method": req.method,
                "payload": {},
                "error": {
                    "code": "UNKNOWN_METHOD",
                    "message": f"unsupported worker method: {req.method}",
                    "retryable": False,
                },
            }

        return {
            "protocol_version": 1,
            "message_id": req.message_id + "-res",
            "correlation_id": req.message_id,
            "agent_id": req.agent_id,
            "task_id": req.task_id,
            "kind": "response",
            "method": req.method,
            "payload": result,
            "error": None,
        }
    except Exception as exc:
        return {
            "protocol_version": 1,
            "message_id": req.message_id + "-err",
            "correlation_id": req.message_id,
            "agent_id": req.agent_id,
            "task_id": req.task_id,
            "kind": "error",
            "method": req.method,
            "payload": {},
            "error": {
                "code": "PERMISSION_DENIED" if isinstance(exc, PermissionError) else "INTERNAL_ERROR",
                "message": str(exc),
                "retryable": False,
            },
        }


def main() -> None:
    spec_dir = Path(os.environ.get("DSI_SPEC_DIR", "specifications"))
    if "--stdio" in sys.argv:
        line = sys.stdin.readline()
        if not line:
            return
        resp = handle_stdio_request(spec_dir, line)
        sys.stdout.write(json.dumps(resp) + "\n")
        sys.stdout.flush()
        return

    state = worker_bootstrap(spec_dir=spec_dir, brain_ready=False)
    print(json.dumps(state, indent=2))


if __name__ == "__main__":
    main()
