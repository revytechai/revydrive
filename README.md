# REVYDrive

<!-- Copyright (c) 2026 REVYTECH, Inc. -->

**An operations cockpit for AI coding agents.** REVYDrive wraps coding agents (Antigravity `agy`, Claude Code, OpenAI Codex, Aider, OpenCode, and local models via Ollama / LiteLLM) in a visual interface that surfaces what matters: **what's being built, what needs a decision, and what just shipped.**

It is built for developers and operators who orchestrate agent fleets. Agents run; you watch progress, approve risky steps, and see what shipped.

## Layout
| Path | What |
|------|------|
| `apps/desktop` | Desktop app (Linux / macOS / FreeBSD) — Tauri v2 (Rust) + React 19 + TypeScript + Vite |
| `packages/ui` | `@revydrive/ui` — design tokens (brand palette, type) |
| `packages/core` | `@revydrive/core` — shared agent-event risk model + output classifier |

## Quickstart
Prerequisites: **Node 22+**, **pnpm 10+**, **Rust** (stable) + [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm tauri:dev      # run the desktop app in dev
pnpm build:desktop  # typecheck + build the frontend
```

## AI & Model Gateways
REVYDrive supports direct OpenAPI / OpenAI-compatible gateways:
- **REVYTECH LiteLLM Gateway**: `https://llm.cloudbsd.org` (aliases `default`, `default-mlapointe`, `minimax`, `minimax-mlapointe`)
- **Local Ollama**: `http://localhost:11434/v1`
- **Local LiteLLM**: `http://localhost:4000/v1`
- **Cloud / Direct Endpoints**: Antigravity (`agy`), Claude Code, Anthropic API, OpenAI API

## License
[Apache-2.0](./LICENSE).
