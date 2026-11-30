"""Read-only `.md` DNA loader and integrity verifier for the Python worker."""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path

from agent_dsi.protocol import BrainReadiness, ContractValidationError


@dataclass(frozen=True, slots=True)
class DnaBundle:
    dna_version: str
    documents: dict[str, str]


def load_dna_instructions(spec_dir: Path) -> DnaBundle:
    """Load `specifications/*.md` instructions and verify SHA-256 hashes from MANIFEST.json."""
    manifest_path = spec_dir / "MANIFEST.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    documents: dict[str, str] = {}

    for filename, meta in manifest.get("files", {}).items():
        md_path = spec_dir / filename
        raw = md_path.read_bytes()
        actual_sha256 = hashlib.sha256(raw).hexdigest()
        expected_sha256 = meta["sha256"]
        if actual_sha256 != expected_sha256:
            raise ContractValidationError(
                f"DNA checksum mismatch for {filename}: expected {expected_sha256}, got {actual_sha256}"
            )
        documents[filename] = raw.decode("utf-8")

    return DnaBundle(dna_version=str(manifest["dna_version"]), documents=documents)


def require_brain_for_growth(readiness: BrainReadiness, step_name: str) -> None:
    """Enforce that Transmutation and Transfiguration only begin after acquiring an LLM API key."""
    if readiness != BrainReadiness.BRAIN_ACQUIRED:
        raise PermissionError(
            f"Cannot start {step_name}: LLM brain API key is not configured ({readiness.value})"
        )
