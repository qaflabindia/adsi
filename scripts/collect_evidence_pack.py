#!/usr/bin/env python3
"""Collect TAGOF v1.4 Assurance Evidence Pack and measured baseline footprint (`LOG-05`)."""

from __future__ import annotations

import json
import pathlib
import platform
import time


def main() -> int:
    root = pathlib.Path(__file__).resolve().parents[1]
    out_dir = root / "evaluations" / "evidence_pack"
    out_dir.mkdir(parents=True, exist_ok=True)

    manifest = json.loads((root / "specifications" / "MANIFEST.json").read_text(encoding="utf-8"))
    bin_runtime = root / "target" / "release" / "dsi-runtime"
    bin_cli = root / "target" / "release" / "dsi-cli"
    ui_js = root / "interface" / "dist" / "assets" / "bundle.js"
    ui_css = root / "interface" / "dist" / "assets" / "bundle.css"

    pack = {
        "schema_version": 1,
        "generated_at_ms": int(time.time() * 1000),
        "platform": {
            "system": platform.system(),
            "release": platform.release(),
            "machine": platform.machine(),
            "python_version": platform.python_version(),
        },
        "dna_version": manifest["dna_version"],
        "dna_files_hashed": len(manifest["files"]),
        "measured_footprints_bytes": {
            "dsi_runtime_release": bin_runtime.stat().st_size if bin_runtime.exists() else None,
            "dsi_cli_release": bin_cli.stat().st_size if bin_cli.exists() else None,
            "ui_bundle_js": ui_js.stat().st_size if ui_js.exists() else None,
            "ui_bundle_css": ui_css.stat().st_size if ui_css.exists() else None,
        },
        "tagof_controls_verified_by_suite": {
            "PRM-01_PRM-06_PRM-08": ["contracts", "phase2_e2e", "phase4_e2e"],
            "TOL-01_TOL-02_TOL-03_TOL-04_TOL-06_TOL-08": ["phase1_e2e", "phase2_e2e"],
            "AGT-01_AGT-02_AGT-03_AGT-04_AGT-05": ["phase2_e2e", "phase3_e2e"],
            "AGT-06_AGT-07_AGT-08_AGT-09": ["phase1_e2e", "phase6_e2e"],
            "OUT-01_OUT-04_OUT-05_OUT-06": ["phase2_e2e", "phase5_e2e"],
            "CHG-01_to_CHG-05": ["phase5_e2e"],
            "LOG-01_LOG-02_LOG-05": ["phase1_e2e", "phase2_e2e", "collect_evidence_pack.py"],
        },
        "known_limitations": [
            "Tauri native shell (interface/src-tauri) requires tauri-cli/macOS bundle signing when distributing a signed .app/.dmg.",
            "External live LLM API calls require owner API key configuration via configure_brain; automated CI suites use deterministic mock_echo.",
            "macOS Seatbelt sandbox-exec requires verification on target host; python_sandboxed skills fail closed otherwise.",
        ],
    }

    out_file = out_dir / "tagof_evidence_pack.json"
    out_file.write_text(json.dumps(pack, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {out_file}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
