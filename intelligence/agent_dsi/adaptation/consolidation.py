"""Experience consolidation (Photosynthesis) deduplicating candidate lessons with evidence links."""

from __future__ import annotations

from typing import Any


def consolidate_lessons(raw_lessons: list[dict[str, Any]], limit: int = 20) -> list[dict[str, Any]]:
    """Deduplicate reflection lessons while preserving source evidence IDs and epistemic labels."""
    seen: set[str] = set()
    consolidated: list[dict[str, Any]] = []
    for item in raw_lessons:
        text = str(item.get("lesson", "")).strip()
        if not text or text in seen:
            continue
        seen.add(text)
        consolidated.append(
            {
                "evidence_id": str(item.get("evidence_id", "")),
                "epistemic_label": str(item.get("epistemic_label", "hypothesis")),
                "lesson": text,
            }
        )
        if len(consolidated) >= limit:
            break
    return consolidated
