"""Selective inheritance proposal generator for Banyan descendant agents."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

from agent_dsi.cognition.understand import load_dna_instructions, require_brain_for_growth
from agent_dsi.protocol import BrainReadiness


def propose_descendant_spec(spec_dir: Path, payload: dict[str, Any]) -> dict[str, Any]:
    """Propose a bounded descendant specification excluding secrets and private parent history."""
    brain_ready = bool(payload.get("brain_ready", False))
    readiness = (
        BrainReadiness.BRAIN_ACQUIRED if brain_ready else BrainReadiness.DORMANT_NO_BRAIN
    )
    require_brain_for_growth(readiness, "propagation")
    dna = load_dna_instructions(spec_dir)

    domain = str(payload.get("domain", "warehouse")).strip()
    slug = re.sub(r"[^a-z0-9-]+", "-", domain.lower()).strip("-") or "worker"
    child_id = payload.get("child_agent_id") or f"agent-{slug}-01"

    return {
        "dna_version": dna.dna_version,
        "parent_agent_id": payload.get("parent_agent_id", "agent-root-01"),
        "child_agent_id": child_id,
        "domain": domain,
        "inherited_packages": list(payload.get("inherited_packages", [])),
        "excluded_domains": [
            "credentials",
            "parent_private_memory",
            "parent_conversation_history",
        ],
        "budget_usd": float(payload.get("budget_usd", 2.0)),
        "max_depth": int(payload.get("max_depth", 2)),
        "can_propagate": bool(payload.get("can_propagate", True)),
    }
