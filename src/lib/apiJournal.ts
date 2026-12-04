// Calls for journal quartiles from the Scimago (SJR) list (kept apart to keep api.ts short).
import { call } from "./api";
import type { EnrichReport } from "./apiCollection";
import type { JournalTargets } from "./journalTypes";
import type { Quartiles, SjrStatus } from "./quartileTypes";

/** Opens the native file picker; resolves to the new status, or null when cancelled. */
export function importSjr(): Promise<SjrStatus | null> {
  return call<SjrStatus | null>("import_sjr");
}

export function clearSjr(): Promise<SjrStatus> {
  return call<SjrStatus>("clear_sjr");
}

export function quartiles(): Promise<Quartiles> {
  return call<Quartiles>("quartiles");
}

/** CiteScore, SJR, SNIP and subject areas from Scopus for up to 200 journals not looked up yet. */
export function completeScopusJournals(): Promise<EnrichReport> {
  return call<EnrichReport>("complete_scopus_journals");
}

/** Journals of the collection ranked as submission targets for the accepted gaps. */
export function journalTargets(): Promise<JournalTargets> {
  return call<JournalTargets>("journal_targets");
}
