"""View form selector choosing the smallest adequate UI surface for a task intent."""

from __future__ import annotations


def select_view_kind(intent: str) -> str:
    """Choose the minimal UI form matching the current operational intent."""
    normalized = intent.strip().lower()
    if normalized in {"chat", "conversation", "question"}:
        return "conversation"
    if normalized in {"approval", "consent"}:
        return "approval"
    if normalized in {"artefact", "artifact", "preview"}:
        return "artefact"
    if normalized in {"task", "progress"}:
        return "task"
    if normalized in {"inventory_exceptions", "parameter_form", "report_summary", "evolution_review"}:
        return "focused_tool"
    return "compact"
