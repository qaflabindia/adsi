"""Environment and nutrient discovery (Primordial Function #1: Discover)."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from agent_dsi.cognition.understand import load_dna_instructions


def discover_nutrients(spec_dir: Path, runtime_payload: dict[str, Any]) -> dict[str, Any]:
    """Enumerate only runtime-permitted nutrients and verified `.md` DNA instructions."""
    dna = load_dna_instructions(spec_dir)
    workspace_raw = runtime_payload.get("workspace_dir")
    workspace_files: list[str] = []
    if isinstance(workspace_raw, str) and workspace_raw:
        ws = Path(workspace_raw)
        if ws.exists() and ws.is_dir():
            workspace_files = sorted(
                p.name for p in ws.iterdir() if not p.name.startswith(".")
            )[:50]

    return {
        "dna_version": dna.dna_version,
        "dna_documents": sorted(dna.documents.keys()),
        "brain_ready": bool(runtime_payload.get("brain_ready", False)),
        "provider": runtime_payload.get("provider"),
        "model": runtime_payload.get("model"),
        "workspace_entries": workspace_files,
    }
