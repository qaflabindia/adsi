"""Task extraction and plan-first decomposition (L2 Cognition)."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from agent_dsi.cognition.understand import load_dna_instructions


def propose_task_plan(spec_dir: Path, payload: dict[str, Any]) -> dict[str, Any]:
    """Decompose an authorized objective into bounded steps and minimal L1 grants."""
    dna = load_dna_instructions(spec_dir)
    objective = str(payload.get("objective", "")).strip()
    lower = objective.lower()

    steps: list[str] = ["Inspect authorized workspace inputs"]
    grants: list[str] = ["fs.list:."]

    if any(k in lower for k in ("read", "file", "csv", "inventory", "inspect", "reconcile")):
        steps.append("Read permitted workspace source files")
        grants.append("fs.read:*")
    if any(k in lower for k in ("fetch", "web", "url", "research", "http")):
        steps.append("Fetch permitted external source content")
        grants.append("net.fetch:<domain>")
    if any(k in lower for k in ("calculate", "sum", "total", "math", "reconcile")):
        steps.append("Run deterministic verification calculation")
        grants.append("calc.eval:*")
    if any(k in lower for k in ("report", "write", "save", "artefact", "artifact", "summary")):
        steps.append("Produce inspectable artifact with source citations")
        grants.append("artefact.write:*")

    if len(steps) == 1:
        steps.append("Execute bounded reasoning and record verified outcome")

    return {
        "dna_version": dna.dna_version,
        "objective": objective,
        "steps": steps,
        "requested_grants": grants,
    }
