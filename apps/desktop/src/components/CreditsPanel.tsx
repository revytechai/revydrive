// The AI Gateways & Model Endpoints pane in Settings.
import { type CSSProperties } from "react";
import { FiCheckCircle, FiServer, FiCpu, FiTerminal, FiGlobe } from "react-icons/fi";
import { C } from "../theme/colors";
import { FONT_WEIGHT } from "@revydrive/ui";
import { FONT_MONO, FONT_UI } from "../theme/scale";

const container: CSSProperties = {
  display: "flex",
  flexDirection: "column",
  gap: 20,
  fontFamily: FONT_UI,
  color: C.cream,
};

const card: CSSProperties = {
  display: "flex",
  flexDirection: "column",
  gap: 12,
  padding: 16,
  borderRadius: 8,
  background: C.deepForest,
  border: `1px solid ${C.muted}`,
};

const banner: CSSProperties = {
  display: "flex",
  alignItems: "center",
  gap: 10,
  padding: "12px 16px",
  borderRadius: 8,
  background: "rgba(0, 212, 255, 0.08)",
  border: "1px solid rgba(0, 212, 255, 0.3)",
  color: "#00E5FF",
  fontSize: 13,
  fontWeight: FONT_WEIGHT.medium,
};

const gatewayRow: CSSProperties = {
  display: "flex",
  alignItems: "center",
  justifyContent: "space-between",
  padding: "10px 12px",
  borderRadius: 6,
  background: "rgba(255, 255, 255, 0.03)",
  border: `1px solid ${C.muted}`,
};

const endpointBadge: CSSProperties = {
  fontFamily: FONT_MONO,
  fontSize: 11,
  padding: "2px 8px",
  borderRadius: 4,
  background: "rgba(0, 102, 204, 0.2)",
  color: "#66F0FF",
  border: "1px solid rgba(0, 212, 255, 0.2)",
};

export function CreditsPanel() {
  return (
    <div style={container}>
      <div style={banner}>
        <FiCheckCircle size={18} />
        <span>REVYDrive is fully unlocked. No subscription, meter, or credit pack required.</span>
      </div>

      <div style={card}>
        <div style={{ fontSize: 14, fontWeight: FONT_WEIGHT.bold, color: C.cream }}>
          Supported Model Gateways & Providers
        </div>
        <p style={{ margin: 0, fontSize: 13, color: C.cream, opacity: 0.75, lineHeight: 1.5 }}>
          All internal intelligence features (auto-naming, prompt synthesis, follow-up judge, and concierge)
          route through your choice of local or cloud AI gateways:
        </p>

        <div style={{ display: "flex", flexDirection: "column", gap: 8, marginTop: 4 }}>
          <div style={gatewayRow}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <FiServer style={{ color: "#00E5FF" }} />
              <div>
                <div style={{ fontSize: 13, fontWeight: FONT_WEIGHT.semibold }}>REVYTECH LiteLLM Gateway</div>
                <div style={{ fontSize: 11, opacity: 0.6 }}>Aggregated models with team context and Honcho memory</div>
              </div>
            </div>
            <span style={endpointBadge}>https://llm.cloudbsd.org</span>
          </div>

          <div style={gatewayRow}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <FiCpu style={{ color: "#00E5FF" }} />
              <div>
                <div style={{ fontSize: 13, fontWeight: FONT_WEIGHT.semibold }}>Local Ollama / vLLM / LiteLLM</div>
                <div style={{ fontSize: 11, opacity: 0.6 }}>Zero-cloud, 100% offline local inference</div>
              </div>
            </div>
            <span style={endpointBadge}>http://localhost:11434 / :4000</span>
          </div>

          <div style={gatewayRow}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <FiTerminal style={{ color: "#00E5FF" }} />
              <div>
                <div style={{ fontSize: 13, fontWeight: FONT_WEIGHT.semibold }}>CLI Agents & ACP</div>
                <div style={{ fontSize: 11, opacity: 0.6 }}>Antigravity (agy), Claude Code, OpenCode, Aider, Goose</div>
              </div>
            </div>
            <span style={endpointBadge}>Local Subprocesses</span>
          </div>

          <div style={gatewayRow}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <FiGlobe style={{ color: "#00E5FF" }} />
              <div>
                <div style={{ fontSize: 13, fontWeight: FONT_WEIGHT.semibold }}>Direct Cloud Providers</div>
                <div style={{ fontSize: 11, opacity: 0.6 }}>Anthropic API, Google Gemini, OpenAI</div>
              </div>
            </div>
            <span style={endpointBadge}>BYOK / Keyring</span>
          </div>
        </div>
      </div>
    </div>
  );
}
