import { checkRetractions } from "./apiRetractions";

/** Runs batches until nothing is due, a request fails, or `stop` says so. Returns the error, if any. */
export async function runRetractionCheck(again: boolean, onProgress: (remaining: number) => void, stop: () => boolean = () => false): Promise<string | null> {
  for (let first = true; !stop(); first = false) {
    const r = await checkRetractions(again && first);
    if (r.error) return r.error;
    if (r.remaining === 0 || r.checked === 0) return null;
    onProgress(r.remaining);
  }
  return null;
}
