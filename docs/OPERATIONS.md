# Agent-DSI Operations, Packaging & Recovery Guide

## 1. Build & Package

```bash
chmod +x scripts/build_release.sh
./scripts/build_release.sh
python3 scripts/collect_evidence_pack.py
```

Release artifacts are placed in `dist-release/` (`bin/dsi-runtime`, `bin/dsi-cli`, `ui/`, `specifications/`, `org.agentdsi.daemon.plist`), strictly separated from user runtime data in `agent-dsi-data/`.

## 2. Running the Seed

1. Start the protected daemon (`dsi-runtime`) — germinates in `dormant_no_brain` while verifying `specifications/*.md` SHA-256 digests.
2. Configure your LLM "brain" API key into macOS Keychain:
   ```bash
   ./target/release/dsi-cli configure-brain --provider gemini --model gemini-2.5-flash --api-key "<YOUR_KEY>"
   ```
3. Transmutation and Transfiguration unlock automatically once `brain_readiness == "brain_acquired"`.

## 3. Backup, Restore & Emergency Stop

- Backup: `dsi-cli backup`
- Restore: `dsi-cli restore <backup_dir>`
- Export portable bundle: `dsi-cli export`
- Emergency Halt (`AGT-09`): `dsi-cli stop` or `dsi-cli halt <agent-id>`
