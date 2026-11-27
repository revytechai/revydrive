# REVYDrive Master Transition & Execution Plan

> **Date:** 2026-11-27  
> **Author:** Mark LaPointe <mark@cloudbsd.org>  
> **Repository:** [revytechai/revydrive](https://github.com/revytechai/revydrive)  
> **Brand Identity:** REVYDrive (`ai.revytech.revydrive`)  
> **Design Tokens:** REVYTECH Navy (`#00529B`), Electric Cyan (`#00d4ff`), Deep Blue (`#0066cc`), Typography (Outfit / Inter)  
> **Config Law:** CloudBSD XDG Base Directory Specification (`$XDG_CONFIG_HOME/revydrive/config.json`, strict RFC 8259 JSON)

---

## 1. Executive Summary & State of the Union

REVYDrive is transforming from a single-agent, vendor-locked, subscription-metered GUI into an **agent-agnostic and API-agnostic operations platform**. It provides unified worktree isolation, diff review, automated delivery, concierge orchestration, and visual telemetry across **any CLI agent runtime** (Antigravity `agy`, Claude Code, OpenCode, Goose, Aider, Codex) and **any LLM gateway** (LiteLLM, Ollama, vLLM, direct API endpoints).

### What Has Been Accomplished (Current State)
1. **Repository Reset & GitHub Re-creation:**
   - Legacy commit history completely wiped; previous git backup archived to `sparkle.git.bak`.
   - Fresh public repository established at `revytechai/revydrive` with initial clean commits on `main`.
2. **Rebranding Across Source & Crates:**
   - Master configuration updated in `brand.config.json` (`productName: "REVYDrive"`, `slug: "revydrive"`, `bundleIdentifier: "ai.revytech.revydrive"`).
   - Package namespaces updated to `@revydrive/core`, `@revydrive/ui`, `@revydrive/desktop`.
   - Tauri crate renamed to `revydrive` / `revydrive_lib`.
3. **Brand Assets & Redo Images:**
   - Master 1024x1024 vector icon (`app-icon.svg`) created with supersonic REVYTECH HUD telemetry lines.
   - Generated full icon suites for Linux, macOS, and Windows via Tauri icon generator.
   - High-resolution SVG marks and logos created (`revydrive-mark.svg`, `revydrive-logo.svg`) with cyan/blue gradient (`#00E5FF` -> `#0088FF` -> `#00529B`).
4. **Subscription, Paywall & Telemetry Excision:**
   - Stripe $99 upsells, credit dollar badges (`BalanceBadge.tsx`), zero-credit warnings (`ZeroCreditBanner.tsx`), and `AiLockedNotice.tsx` neutralized.
   - Entitlements forced to 100% unlocked (`hasCreditsAbove` returns `true`, auth view returns `"entitled"`).
   - Changelog and update links repointed to GitHub releases (`https://github.com/revytechai/revydrive/releases`).
5. **Debian Packaging & System Installation:**
   - Built and verified `REVYDrive_0.154.0_amd64.deb`.
   - Installed on Ubuntu system at `/usr/bin/revydrive`.
   - Desktop launcher verified at `/usr/share/applications/REVYDrive.desktop` with categories `Development;IDE;Utility;`.
6. **OpenAPI / LiteLLM / Ollama Engine (Rust Backend):**
   - Implemented `src-tauri/src/openapi.rs` supporting standard OpenAI wire format (`POST /v1/chat/completions`, `GET /v1/models`, Ollama `/api/tags` fallback).
   - Added XDG configuration loader/saver (`$XDG_CONFIG_HOME/revydrive/config.json`).
   - Exposed Tauri commands: `openapi_probe`, `openapi_list_models`, `openapi_chat`, `openapi_get_config`, `openapi_save_config`.
   - Integrated into `ai.rs` so internal synthesis and chat fallback can execute through LiteLLM / Ollama before/alongside CLI agent execution.
   - Verified clean compilation with `cargo check` (0 errors).

---

## 2. Immediate Next Steps (Upon Resumption / Boot)

When resuming this session after shutdown:

### Step 1: Connect Settings UI to OpenAPI Commands
- **Target File:** `apps/desktop/src/components/CreditsPanel.tsx`
- **Action:**
  - Add interactive Gateway connection card allowing users to enter/select Base URL (defaulting to local Ollama `http://127.0.0.1:11434/v1`, local LiteLLM `http://127.0.0.1:4000/v1`, or REVYTECH fleet `https://llm.cloudbsd.org/v1`).
  - Add optional API Key input field.
  - Add a **"Test / Probe Gateway"** button invoking `openapi_probe`.
  - Populate available models dynamically from `openapi_list_models` (e.g. `nimble:latest`, `default`, `default-mlapointe`, `minimax`).
  - Add a **"Save Gateway Config"** button calling `openapi_save_config`.

### Step 2: Final Verification of Tests & Clean Legacy References
- Update unit tests in `CreditsPanel.test.tsx`, `changelogService.ts`, and `support.rs` to replace any remaining `sparkle.ai` fixture URLs with `revytech.ai` or local mock paths.
- Run `pnpm test` across changed packages to verify all tests pass.

### Step 3: Rebuild and Reinstall Deb Package
- Run:
  ```bash
  pnpm build:desktop
  pnpm --filter @revydrive/desktop tauri build --bundles deb --ignore-version-mismatches
  sudo apt-get install -y ./apps/desktop/src-tauri/target/release/bundle/deb/REVYDrive_0.154.0_amd64.deb
  ```
- Launch `/usr/bin/revydrive` and verify Gateway settings and prompt completions in the live UI.

---

## 3. Phase 2 Roadmap: Full Agent-Agnostic Engine (ACP & PTY Drivers)

Reference: [Architectural Blueprint](file:///home/mlapointe/.gemini/antigravity-cli/brain/cb913f4c-442a-40c4-a6e2-020bb88f566d/agent_agnostic_blueprint.md)

### 3.1 Agent Driver Interface (`Driver` Trait in Rust)
Create `src-tauri/src/drivers/mod.rs` defining the uniform agent contract:
```rust
pub trait AgentDriver: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn probe_installed(&self) -> DriverInstallStatus;
    fn launch_plan(&self, ctx: &LaunchContext) -> Result<LaunchPlan, DriverError>;
    fn screen_profile(&self) -> &ScreenProfile;
    fn transport_kind(&self) -> TransportKind; // Pty or Acp
}
```

### 3.2 Implemented Agent Drivers
1. **Antigravity Driver (`drivers/antigravity.rs`):**
   - Binary: `agy`
   - Invocation: `agy acp` or interactive PTY.
   - Screen profile: recognizes Gemini tool approvals and prompt markers.
2. **Claude Code Driver (`drivers/claude.rs`):**
   - Binary: `claude`
   - Preserves existing hooks (`sparkle-hook.mjs` -> `revydrive-hook.mjs`) and PTY prompt classifiers.
3. **OpenCode Driver (`drivers/opencode.rs`):**
   - Binary: `opencode`
   - Invocation: `opencode acp` or interactive PTY.
4. **Goose Driver (`drivers/goose.rs`):**
   - Binary: `goose`
   - Invocation: `goose acp` (JSON-RPC over stdio).
5. **Aider Driver (`drivers/aider.rs`):**
   - Binary: `aider`
   - Interactive PTY with `--restore-chat-history` and local model bindings.

### 3.3 LiteLLM Decorated Aliases Integration
Adhere strictly to REVYTECH skill `litellm-decorated-alias`:
- Default plain alias: `default` (no context injection).
- Decorated alias: `default-mlapointe` (injects Honcho memory and REVYTECH skills index).
- MiniMax aliases: `minimax`, `minimax-mlapointe`.
- MCP tools via LiteLLM gateway: `honcho_mlapointe`, `track_openproject_mlapointe`.

---

## 4. Key Files & Reference Index

| Component | Path | Description |
|---|---|---|
| Master Plan | [PLAN.md](file:///home/mlapointe/git/sparkle/PLAN.md) | This transition and execution document |
| Architectural Blueprint | [agent_agnostic_blueprint.md](file:///home/mlapointe/.gemini/antigravity-cli/brain/cb913f4c-442a-40c4-a6e2-020bb88f566d/agent_agnostic_blueprint.md) | Exhaustive multi-driver architectural blueprint |
| OpenAPI Rust Client | [openapi.rs](file:///home/mlapointe/git/sparkle/apps/desktop/src-tauri/src/openapi.rs) | OpenAI / LiteLLM / Ollama gateway implementation |
| AI Chat Handler | [ai.rs](file:///home/mlapointe/git/sparkle/apps/desktop/src-tauri/src/ai.rs) | Chat completion router with OpenAPI preference |
| AI Gateways UI | [CreditsPanel.tsx](file:///home/mlapointe/git/sparkle/apps/desktop/src/components/CreditsPanel.tsx) | Gateway configuration and model discovery pane |
| App Icons | [app-icon.svg](file:///home/mlapointe/git/sparkle/apps/desktop/app-icon.svg) | Master vector identity token |
| Brand Configuration | [brand.config.json](file:///home/mlapointe/git/sparkle/brand.config.json) | Product names, bundle identifiers, URL schemes |
| LiteLLM Skill | [SKILL.md](file:///home/mlapointe/git/skills/skills/litellm-decorated-alias/SKILL.md) | REVYTECH decorated alias guidelines |
| CloudBSD Guidelines | [CONFIGURATION.md](file:///home/mlapointe/git/application_guidelines/Configuration%20Files/CONFIGURATION.md) | XDG and strict JSON rules |

---

## 5. Verification Commands Reference

```bash
# Verify Rust backend builds clean
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml

# Check local Ollama status
curl -s http://127.0.0.1:11434/v1/models | jq .

# Check local LiteLLM status
curl -s http://127.0.0.1:4000/v1/models -H "Authorization: Bearer sk-anything" | jq .

# Build Desktop UI and bundle Debian package
pnpm build:desktop
pnpm --filter @revydrive/desktop tauri build --bundles deb --ignore-version-mismatches

# Install package
sudo apt-get install -y ./apps/desktop/src-tauri/target/release/bundle/deb/REVYDrive_0.154.0_amd64.deb
```
