"""Post-task reflection over observed outcomes and failures (Photosynthesis / L2 Reflective)."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from agent_dsi.adaptation.consolidation import consolidate_lessons
from agent_dsi.cognition.understand import load_dna_instructions


def reflect_on_history(spec_dir: Path, payload: dict[str, Any]) -> dict[str, Any]:
    """Analyze completed/failed tasks and action attempts without rewriting historical evidence."""
    dna = load_dna_instructions(spec_dir)
    tasks = list(payload.get("tasks", []))
    attempts = list(payload.get("attempts", []))

    raw_observations: list[dict[str, Any]] = []
    for attempt in attempts:
        status = str(attempt.get("status", ""))
        tool = str(attempt.get("tool_name", "unknown"))
        attempt_id = str(attempt.get("attempt_id", ""))
        if status in {"denied", "failed", "uncertain"}:
            summary = str(attempt.get("output_summary") or status)
            raw_observations.append(
                {
                    "evidence_id": attempt_id,
                    "epistemic_label": "hypothesis",
                    "lesson": f"Tool '{tool}' ended with status '{status}': {summary[:240]}",
                }
            )

    for task in tasks:
        if task.get("state") == "completed":
            raw_observations.append(
                {
                    "evidence_id": str(task.get("task_id", "")),
                    "epistemic_label": "hypothesis",
                    "lesson": f"Objective completed cleanly: {str(task.get('objective', ''))[:160]}",
                }
            )

    lessons = consolidate_lessons(raw_observations)
    return {
        "dna_version": dna.dna_version,
        "tasks_reviewed": len(tasks),
        "attempts_reviewed": len(attempts),
        "lessons": lessons,
    }
