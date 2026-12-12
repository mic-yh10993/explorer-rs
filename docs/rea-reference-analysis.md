# REA reference analysis

This document records the bounded, offline REA analysis used for the ExplorerRS compatibility work. The reference binaries were supplied in `ExplorerComponents.7z`; they are reference inputs only and are not linked or redistributed by ExplorerRS.

## Observed artifacts

| Artifact | Format | Architecture | Size | SHA-256 |
|---|---|---:|---:|---|
| `explorer.exe` | PE | x86_64 | 3,187,248 bytes | `7d6628bd598d2cbe4305ec7091893ce2b1c10aee2b09ab1a901fca5ae5759ee7` |
| `explorerframe.dll` | PE | x86_64 | 2,859,008 bytes | `942ed93ae4f953469fd17495a625467eab9149b96600f27dee03b484a85153f6` |
| `Taskbar.View.dll` | PE | x86_64 | 11,067,392 bytes | `c3f61e369875fa0f077d3593e4480d070a2537f15b5fd551d47d0dd758d64699` |

REA identified each file as a materialized x86_64 PE artifact with verified source bytes. Each inspection produced a stable Evidence ID and an artifact-graph manifest.

## What this proves

- The supplied reference set contains native Windows PE components, not UWP source code or a directly reusable Rust implementation.
- The reference set is suitable for compatibility-oriented inventory and later behavior comparison.
- The implementation target should be the public Win32/Shell behavior exposed to users: navigation, enumeration, selection, file operations, dialogs, context menus, accessibility, and Windows version compatibility.

## Current limitation

The present sandbox has no connected REA MCP client and no configured Ghidra, IDA, JADX, Kuna, or Hopper provider. The REA command used here is therefore the safe artifact-graph inspection path; it does **not** execute the binaries, recover private source, or provide function-level decompilation. Future provider-backed work must continue as clean-room behavioral compatibility work and must not copy Microsoft's private implementation or proprietary assets.

## Reproducible command

```text
npx -y rea-agents@latest inspect-artifact /absolute/path/to/explorer.exe --json
```
