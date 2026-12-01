// Research agent: OpenAI plans, Celah's own functions run. Steps stream as "agent-step" events.
import { call } from "./api";

export interface AgentStep {
  tool: string;
  label: string;
  status: "running" | "done" | "error" | "waiting" | "declined";
  summary: string;
}

export interface AgentPending {
  tool: string;
  label: string;
  arguments: Record<string, unknown>;
}

export interface AgentRun {
  id: string;
  prompt: string;
  steps: AgentStep[];
  pending: AgentPending | null;
  answer: string | null;
  error: string | null;
}

export const AGENT_EVENT = "agent-step";
export const agentStart = (prompt: string, followUp: boolean) => call<AgentRun>("agent_start", { prompt, followUp });
export const agentDecide = (approve: boolean) => call<AgentRun>("agent_decide", { approve });
export const agentCurrent = () => call<AgentRun | null>("agent_current");
export const agentReset = () => call<void>("agent_reset");
