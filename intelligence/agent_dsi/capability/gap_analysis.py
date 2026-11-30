"""Search active verified skills before synthesizing a new candidate."""

from __future__ import annotations

from typing import Any


def find_reusable_skill(
    objective: str,
    existing_active_skills: list[dict[str, Any]],
) -> dict[str, Any] | None:
    """Return an already-active verified skill matching the objective, if any."""
    obj_words = {w.strip(".,:;!?").lower() for w in objective.split() if len(w) > 3}
    for skill in existing_active_skills:
        pid = str(skill.get("package_id", "")).lower()
        desc = str(skill.get("description", "")).lower()
        if any(w in pid or w in desc for w in obj_words):
            return skill
    return None
