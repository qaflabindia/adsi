"""Contract, DNA verification, and brain-acquisition gate tests for Python worker."""

from __future__ import annotations

import json
import sys
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "intelligence"))

from agent_dsi.adaptation.context import format_bounded_context
from agent_dsi.cognition.understand import load_dna_instructions, require_brain_for_growth
from agent_dsi.protocol import (
    AawdsProfile,
    BrainReadiness,
    ContractValidationError,
    IpcEnvelope,
    LineageRecord,
    ViewSpec,
)
from agent_dsi.worker import handle_stdio_request, worker_bootstrap


class ContractAndDnaTests(unittest.TestCase):
    def test_dna_markdown_instructions_verified(self) -> None:
        dna = load_dna_instructions(REPO_ROOT / "specifications")
        self.assertIn("GENESIS.md", dna.documents)
        self.assertIn("CONSTITUTION.md", dna.documents)
        self.assertIn("TRANSMUTATION.md", dna.documents)
        self.assertIn("TRANSFIGURATION.md", dna.documents)

    def test_brain_gate_blocks_growth_until_llm_key_acquired(self) -> None:
        dormant = worker_bootstrap(REPO_ROOT / "specifications", brain_ready=False)
        self.assertEqual(dormant["brain_readiness"], "dormant_no_brain")
        self.assertFalse(dormant["can_transmute"])
        self.assertFalse(dormant["can_transfigure"])
        with self.assertRaises(PermissionError):
            require_brain_for_growth(BrainReadiness.DORMANT_NO_BRAIN, "transmutation")

        ready = worker_bootstrap(REPO_ROOT / "specifications", brain_ready=True)
        self.assertEqual(ready["brain_readiness"], "brain_acquired")
        self.assertTrue(ready["can_transmute"])
        self.assertTrue(ready["can_transfigure"])

    def test_contract_fixtures(self) -> None:
        fixtures = REPO_ROOT / "contracts" / "fixtures"

        ipc = IpcEnvelope.from_dict(json.loads((fixtures / "ipc.valid.json").read_text()))
        self.assertEqual(ipc.protocol_version, 1)

        arch = AawdsProfile.from_dict(
            json.loads((fixtures / "architecture.valid.json").read_text())
        )
        self.assertEqual(arch.agent_id, "agent-root-01")
        with self.assertRaises(ContractValidationError):
            AawdsProfile.from_dict(
                json.loads((fixtures / "architecture.invalid.json").read_text())
            )

        view = ViewSpec.from_dict(
            json.loads((fixtures / "interface.valid.json").read_text())
        )
        self.assertEqual(view.kind, "focused_tool")
        with self.assertRaises(ContractValidationError):
            ViewSpec.from_dict(
                json.loads((fixtures / "interface.invalid.json").read_text())
            )

        lineage = LineageRecord.from_dict(
            json.loads((fixtures / "lineage.valid.json").read_text())
        )
        self.assertEqual(lineage.generation_depth, 1)
        with self.assertRaises(ContractValidationError):
            LineageRecord.from_dict(
                json.loads((fixtures / "lineage.invalid.json").read_text())
            )

    def test_stdio_discover_and_reason_respect_brain_gate(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        disc_req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-1",
                "kind": "request",
                "method": "discover_environment",
                "payload": {"brain_ready": False},
            }
        )
        disc_resp = handle_stdio_request(spec_dir, disc_req)
        self.assertEqual(disc_resp["kind"], "response")
        self.assertIn("GENESIS.md", disc_resp["payload"]["dna_documents"])

        chat_blocked = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-2",
                "kind": "request",
                "method": "submit_message",
                "payload": {"brain_ready": False, "user_message": "hi"},
            }
        )
        blocked_resp = handle_stdio_request(spec_dir, chat_blocked)
        self.assertEqual(blocked_resp["kind"], "error")
        self.assertEqual(blocked_resp["error"]["code"], "PERMISSION_DENIED")

        chat_ok = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-3",
                "kind": "request",
                "method": "submit_message",
                "payload": {"brain_ready": True, "user_message": "hi", "history": []},
            }
        )
        ok_resp = handle_stdio_request(spec_dir, chat_ok)
        self.assertEqual(ok_resp["kind"], "response")
        self.assertIn("GENESIS.md", ok_resp["payload"]["system_prompt"])

    def test_propose_task_and_bounded_context(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-4",
                "kind": "request",
                "method": "propose_task",
                "payload": {
                    "objective": "Read CSV inventory, calculate totals, and write summary report"
                },
            }
        )
        resp = handle_stdio_request(spec_dir, req)
        self.assertEqual(resp["kind"], "response")
        self.assertIn("fs.read:*", resp["payload"]["requested_grants"])
        self.assertIn("artefact.write:*", resp["payload"]["requested_grants"])

        ctx = format_bounded_context(
            [{"epistemic_label": "observation", "source_id": "msg-1", "excerpt": "Total is 42"}]
        )
        self.assertIn("[observation | source=msg-1]", ctx)

    def test_reflect_and_consolidate_lessons(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-5",
                "kind": "request",
                "method": "reflect",
                "payload": {
                    "tasks": [{"task_id": "t-1", "state": "completed", "objective": "Test task"}],
                    "attempts": [
                        {"attempt_id": "a-1", "tool_name": "fs.read", "status": "denied", "output_summary": "traversal"},
                        {"attempt_id": "a-2", "tool_name": "fs.read", "status": "denied", "output_summary": "traversal"},
                    ],
                },
            }
        )
        resp = handle_stdio_request(spec_dir, req)
        self.assertEqual(resp["kind"], "response")
        # Duplicate lessons consolidated cleanly
        self.assertEqual(len(resp["payload"]["lessons"]), 2)
        self.assertEqual(resp["payload"]["lessons"][0]["epistemic_label"], "hypothesis")

    def test_render_view_respects_brain_gate_and_generates_forms(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        blocked_req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-6",
                "kind": "request",
                "method": "render_view",
                "payload": {"brain_ready": False, "intent": "inventory_exceptions"},
            }
        )
        blocked = handle_stdio_request(spec_dir, blocked_req)
        self.assertEqual(blocked["kind"], "error")
        self.assertEqual(blocked["error"]["code"], "PERMISSION_DENIED")

        ok_req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-7",
                "kind": "request",
                "method": "render_view",
                "payload": {
                    "brain_ready": True,
                    "task_id": "task-99",
                    "intent": "inventory_exceptions",
                },
            }
        )
        ok_resp = handle_stdio_request(spec_dir, ok_req)
        self.assertEqual(ok_resp["kind"], "response")
        self.assertEqual(ok_resp["payload"]["view"]["kind"], "focused_tool")
        self.assertEqual(ok_resp["payload"]["view"]["actions"][0]["operation"], "inventory.accept_match")

    def test_propose_skill_resolves_reuse_before_synthesis(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        req_new = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-8",
                "kind": "request",
                "method": "propose_skill",
                "payload": {
                    "brain_ready": True,
                    "objective": "Reconcile warehouse SKU identifiers",
                    "sample_input": {
                        "left_records": [{"id": "SKU-101"}],
                        "right_records": [{"id": "WHB-101"}],
                    },
                    "existing_active_skills": [],
                },
            }
        )
        res_new = handle_stdio_request(spec_dir, req_new)
        self.assertEqual(res_new["kind"], "response")
        self.assertEqual(res_new["payload"]["action"], "create_candidate")
        self.assertFalse(res_new["payload"]["package"]["definition"]["drop_unmatched"])

        req_reuse = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-9",
                "kind": "request",
                "method": "propose_skill",
                "payload": {
                    "brain_ready": True,
                    "objective": "Reconcile new warehouse identifiers",
                    "existing_active_skills": [
                        {
                            "package_id": "reconcile.key_normaliser",
                            "version": "0.1.0",
                            "description": "Reconcile warehouse SKU identifiers",
                        }
                    ],
                },
            }
        )
        res_reuse = handle_stdio_request(spec_dir, req_reuse)
        self.assertEqual(res_reuse["payload"]["action"], "reuse")

    def test_propose_propagation_excludes_secrets_and_private_memory(self) -> None:
        spec_dir = REPO_ROOT / "specifications"
        req = json.dumps(
            {
                "protocol_version": 1,
                "message_id": "m-10",
                "kind": "request",
                "method": "propose_propagation",
                "payload": {
                    "brain_ready": True,
                    "domain": "Warehouse B",
                    "inherited_packages": ["reconcile.key_normaliser"],
                },
            }
        )
        res = handle_stdio_request(spec_dir, req)
        self.assertEqual(res["kind"], "response")
        self.assertIn("credentials", res["payload"]["excluded_domains"])
        self.assertIn("parent_private_memory", res["payload"]["excluded_domains"])


if __name__ == "__main__":
    unittest.main()
