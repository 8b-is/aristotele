# Security Policy

## Sovereign Safety Model (*Reasons Are Not Permissions*)

- **Zero CoT Authority:** Model text tokens never grant side-effect permissions.
- **4-Rung `honest-auth` Capabilities:** Tool and network invocations require a verified keyed BLAKE3 `CapabilityToken` at the required rung (`Rung0ReadOnly` through `Rung3ExternalNet`).
- **Workspace Jail & Command Policy:** File tools canonicalize paths against `workspace_root` to prevent directory traversal, and `run_command` enforces `policy.json` allowlist/denylist rules without shell interpolation.
- **Tamper-Evident `SPHIST/1` WAL:** Every `Pop`, `Bind`, `Refuse`, and `Collapse` transition seals a 64-byte `0x62` wire frame chained monotonically via BLAKE3-24 hashes.

## Reporting Issues

Please open a private GitHub Security Advisory on `8b-is/aristotele` or contact the maintainers directly rather than posting exploitable details in public issues.
