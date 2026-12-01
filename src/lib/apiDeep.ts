// Deep checks of gaps, topic forecasts and conflicting claims between papers.
import { call } from "./api";

export interface DeepEvidence {
  source: "fulltext" | "recent" | "collection";
  title: string;
  year: number | null;
  stance: "supports" | "challenges";
  quote: string;
}

export interface DeepCheck {
  verdict: "open" | "partly" | "answered";
  summary: string;
  evidence: DeepEvidence[];
  feasibility: number;
  parts: { label: string; value: number; why: string }[];
  methods: string[];
  datasets: string[];
  publicDatasets: string[];
  recentMatching: number;
  fulltextUsed: boolean;
}

export const getDeepCheck = (gapKey: string) => call<DeepCheck | null>("get_deep_check", { gapKey });
export const deepCheckGap = (gapKey: string) => call<DeepCheck>("deep_check_gap", { gapKey });

export interface Projection {
  year: number;
  share: number;
  low: number;
  high: number;
}

export interface KeywordForecast {
  label: string;
  documents: number;
  years: number[];
  counts: number[];
  shares: number[];
  next: Projection[];
  growth: number;
  citationRatio: number;
  status: "rising" | "early" | "stable" | "falling";
  /** False when too few papers per year give a wide range. */
  confident: boolean;
}

export interface Forecast {
  from: number;
  to: number;
  totals: number[];
  keywords: KeywordForecast[];
}

export const topicForecast = () => call<Forecast>("topic_forecast");

export interface ConflictView {
  paperA: number;
  paperB: number;
  about: string;
  claimA: string;
  claimB: string;
  citeA: string;
  citeB: string;
}

export const topicConflicts = (title: string) => call<ConflictView[]>("topic_conflicts", { title });
export const findConflicts = (k: number, topic: number, title: string) => call<ConflictView[]>("find_conflicts", { k, topic, title });
