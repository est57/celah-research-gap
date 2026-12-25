// AI helpers (OpenAI, Google Gemini or DeepSeek): screening suggestions and semantic topics. Keys stay in the backend.
import { call } from "./api";

export type AiProvider = "openai" | "gemini" | "deepseek";
/** The AI provider the AI features use. */
export const aiProvider = () => call<AiProvider>("ai_provider");
export const setAiProvider = (provider: AiProvider) => call<AiProvider>("set_ai_provider", { provider });

export interface AiRun {
  suggested: number;
  remaining: number;
  error: string | null;
}

/** Saved criteria and how many unscreened documents still have no suggestion. */
export const screeningCriteria = () => call<[string, number]>("screening_criteria");
/** Saves the criteria only; changed criteria remove earlier suggestions. */
export const saveScreeningCriteria = (criteria: string) => call<[string, number]>("save_screening_criteria", { criteria });
/** Saves the criteria and asks for suggestions on up to 50 unscreened documents. */
export const aiScreenSuggest = (criteria: string) => call<AiRun>("ai_screen_suggest", { criteria });

export interface EmbedRun {
  embedded: number;
  remaining: number;
  error: string | null;
}

export interface SemanticTopic {
  id: number;
  size: number;
  terms: string[];
  samples: { paperId: number; title: string; year: number | null }[];
  recentShare: number;
}

export interface SemanticTopics {
  documents: number;
  topics: SemanticTopic[];
  collectionRecentShare: number;
}

export interface TopicName {
  id: number;
  name: string;
  summary: string;
}

export const embeddingsPending = () => call<number>("embeddings_pending");
export const embedDocuments = () => call<EmbedRun>("embed_documents");
export const semanticTopics = (k: number) => call<SemanticTopics>("semantic_topics", { k });
export const nameSemanticTopics = (k: number) => call<TopicName[]>("name_semantic_topics", { k });

export interface ReviewDraft {
  paragraphs: string[];
  references: string[];
}

/** Synthesis paragraphs for one topic, with author-year citations to collection documents. */
export const topicReviewDraft = (k: number, topic: number, title: string) => call<ReviewDraft>("topic_review_draft", { k, topic, title });

export interface SavedDraft extends ReviewDraft {
  id: number;
  title: string;
  /** UTC, "YYYY-MM-DD HH:MM:SS". */
  createdAt: string;
}

export const listReviewDrafts = () => call<SavedDraft[]>("list_review_drafts");
export const deleteReviewDraft = (id: number) => call<boolean>("delete_review_draft", { id });
/** Chapter 2 as Word: saved drafts, references and the matrix appendix; null when cancelled. */
export const exportChapter = () => call<{ file: string; count: number } | null>("export_chapter");
