import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { isDesktop } from "../lib/api";
import { AGENT_EVENT, agentCurrent, agentDecide, agentReset, agentStart, type AgentRun } from "../lib/apiAgent";

const sample = import.meta.env.DEV ? () => import("../dev/sampleAgent").then((m) => m.SAMPLE_AGENT) : null;

/** The current agent conversation, updated live from backend events while it runs. */
export function useAgent() {
  const [run, setRun] = useState<AgentRun | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const desktop = isDesktop();

  useEffect(() => {
    if (!desktop) {
      sample?.().then(setRun).catch(() => undefined);
      return;
    }
    agentCurrent().then(setRun).catch(() => undefined);
    const stop = listen<AgentRun>(AGENT_EVENT, (e) => setRun(e.payload));
    return () => {
      void stop.then((off) => off());
    };
  }, [desktop]);

  const act = async (task: () => Promise<AgentRun>) => {
    setBusy(true);
    setError(null);
    try {
      setRun(await task());
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return {
    run, busy, error, desktop,
    ask: (prompt: string, followUp: boolean) => act(() => agentStart(prompt, followUp)),
    decide: (approve: boolean) => act(() => agentDecide(approve)),
    reset: async () => {
      if (desktop) await agentReset().catch(() => undefined);
      setRun(null);
    },
  };
}
