"""Declarative ViewSpec generator adhering strictly to `contracts/interface.schema.json`."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from agent_dsi.cognition.understand import load_dna_instructions, require_brain_for_growth
from agent_dsi.protocol import BrainReadiness, ViewSpec
from agent_dsi.transfiguration.view_selector import select_view_kind


def generate_view_spec(spec_dir: Path, payload: dict[str, Any]) -> dict[str, Any]:
    """Generate a bounded declarative ViewSpec after verifying `.md` DNA & brain acquisition."""
    brain_ready = bool(payload.get("brain_ready", False))
    readiness = (
        BrainReadiness.BRAIN_ACQUIRED if brain_ready else BrainReadiness.DORMANT_NO_BRAIN
    )
    require_brain_for_growth(readiness, "transfiguration")
    dna = load_dna_instructions(spec_dir)

    task_id = str(payload.get("task_id", "task-ui"))
    intent = str(payload.get("intent", "inventory_exceptions"))
    data = dict(payload.get("data") or {})
    kind = select_view_kind(intent)

    if intent == "parameter_form":
        raw_spec: dict[str, Any] = {
            "schema_version": 1,
            "view_id": f"{task_id}-params",
            "task_id": task_id,
            "kind": kind,
            "title": "Configure Reconciliation Parameters",
            "contract_on_complete": True,
            "components": [
                {
                    "id": "guidance",
                    "type": "text",
                    "data": "Specify identifier normalization tolerance before running reconciliation.",
                },
                {
                    "id": "reporting_period",
                    "type": "form_input",
                    "label": "Reporting Period",
                    "input_type": "text",
                    "required": True,
                },
                {
                    "id": "match_mode",
                    "type": "form_input",
                    "label": "Matching Mode",
                    "input_type": "select",
                    "options": ["strict_normalized", "fuzzy_sku", "exact_only"],
                    "required": True,
                },
            ],
            "actions": [
                {
                    "id": "submit_params",
                    "operation": "task.submit_parameters",
                    "label": "Run With Parameters",
                    "requires_approval": False,
                },
                {
                    "id": "contract_ui",
                    "operation": "view.contract",
                    "label": "Return to Compact",
                    "requires_approval": False,
                },
            ],
        }
    else:
        rows = data.get(
            "rows",
            [
                ["SKU-101", "WHB-0101", "Servo Valve", "0.94"],
                ["SKU-204", "WHB-204X", "Pressure Gauge", "0.88"],
            ],
        )
        raw_spec = {
            "schema_version": 1,
            "view_id": f"{task_id}-exceptions",
            "task_id": task_id,
            "kind": kind,
            "title": "Resolve Inventory Exceptions",
            "contract_on_complete": True,
            "components": [
                {
                    "id": "exception-status",
                    "type": "status",
                    "label": "Pending Exceptions",
                    "data": {"state": "awaiting_review", "count": len(rows)},
                },
                {
                    "id": "exceptions-table",
                    "type": "table",
                    "label": "Paired Candidate Records",
                    "data": {
                        "columns": ["left_id", "right_id", "item_name", "confidence"],
                        "rows": rows,
                    },
                },
                {
                    "id": "match-summary-chart",
                    "type": "chart",
                    "label": "Confidence Distribution",
                    "data": {
                        "labels": ["High (>=0.9)", "Review (<0.9)"],
                        "values": [1, max(0, len(rows) - 1)],
                    },
                },
                {
                    "id": "selected_pair",
                    "type": "form_input",
                    "label": "Pair ID to Resolve",
                    "input_type": "text",
                    "required": True,
                },
            ],
            "actions": [
                {
                    "id": "accept_pair",
                    "operation": "inventory.accept_match",
                    "label": "Accept Match",
                    "requires_approval": False,
                },
                {
                    "id": "reject_pair",
                    "operation": "inventory.reject_match",
                    "label": "Reject Match",
                    "requires_approval": False,
                },
                {
                    "id": "contract_ui",
                    "operation": "view.contract",
                    "label": "Done / Contract",
                    "requires_approval": False,
                },
            ],
        }

    # Validate locally against Python contract before returning to Rust L5 UI gate
    ViewSpec.from_dict(raw_spec)
    return {
        "dna_version": dna.dna_version,
        "view": raw_spec,
    }
