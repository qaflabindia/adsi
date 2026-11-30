"""Bounded retrieval context formatter preserving epistemic provenance."""

from __future__ import annotations

from typing import Any


def format_bounded_context(records: list[dict[str, Any]], max_chars: int = 4000) -> str:
    """Format retrieved observations with provenance tags without promoting guesses to facts."""
    lines: list[str] = []
    used = 0
    for rec in records:
        label = str(rec.get("epistemic_label", "observation"))
        source = str(rec.get("source_id", "unknown"))
        excerpt = str(rec.get("excerpt", ""))[:600]
        entry = f"[{label} | source={source}] {excerpt}"
        if used + len(entry) + 1 > max_chars:
            break
        lines.append(entry)
        used += len(entry) + 1
    return "\n".join(lines)
