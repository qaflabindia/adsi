"""Transmutation candidate synthesizer (L1+L2): builds declarative rules from sample observations."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

from agent_dsi.capability.gap_analysis import find_reusable_skill
from agent_dsi.cognition.understand import load_dna_instructions, require_brain_for_growth
from agent_dsi.protocol import BrainReadiness

_PREFIX_RE = re.compile(r"^([A-Za-z]+[-_/])")


def synthesize_declarative_candidate(spec_dir: Path, payload: dict[str, Any]) -> dict[str, Any]:
    """Resolve existing active skills first; otherwise synthesize a declarative candidate package."""
    brain_ready = bool(payload.get("brain_ready", False))
    readiness = (
        BrainReadiness.BRAIN_ACQUIRED if brain_ready else BrainReadiness.DORMANT_NO_BRAIN
    )
    require_brain_for_growth(readiness, "transmutation")
    dna = load_dna_instructions(spec_dir)

    objective = str(payload.get("objective", "")).strip()
    existing = list(payload.get("existing_active_skills", []))
    force_new = bool(payload.get("force_new", False))

    if not force_new:
        reusable = find_reusable_skill(objective, existing)
        if reusable is not None:
            return {
                "dna_version": dna.dna_version,
                "action": "reuse",
                "package_id": reusable["package_id"],
            }

    sample = dict(payload.get("sample_input") or {})
    left_records = list(sample.get("left_records", []))
    right_records = list(sample.get("right_records", []))

    prefixes: list[str] = []
    strip_chars: list[str] = []
    for rec in left_records + right_records:
        raw_id = str(rec.get("id", ""))
        m = _PREFIX_RE.match(raw_id)
        if m:
            pref = m.group(1).upper()
            if pref not in prefixes:
                prefixes.append(pref)
        for sep in ("/", "-", "_"):
            if sep in raw_id and sep not in strip_chars:
                # Strip separators when comparing heterogeneously formatted codes
                strip_chars.append(sep)

    version = str(payload.get("target_version") or "0.1.0")
    package_id = "reconcile.key_normaliser"

    candidate = {
        "schema_version": 1,
        "package_id": package_id,
        "version": version,
        "content_hash": None,
        "kind": "declarative_rule",
        "lifecycle_state": "candidate",
        "description": f"Synthesized declarative key-normalization & collision-isolation rule for: {objective[:120]}",
        "requested_permissions": [
            {
                "capability": "fs.read",
                "scope": "inputs/*",
                "reversibility": "reversible",
            }
        ],
        "input_schema": {
            "type": "object",
            "required": ["left_records", "right_records"],
        },
        "output_schema": {
            "type": "object",
            "required": ["matched", "unmatched_left", "unmatched_right", "ambiguous"],
        },
        "definition": {
            "engine": "key_reconcile_v1",
            "key_field": "id",
            "uppercase": True,
            "strip_alpha_prefix": len(prefixes) >= 2,
            "strip_prefixes": prefixes,
            "strip_chars": strip_chars,
            "drop_unmatched": False,
        },
        "view_intent": "inventory_exceptions",
        "supersedes_version": None,
    }

    return {
        "dna_version": dna.dna_version,
        "action": "create_candidate",
        "package": candidate,
    }
