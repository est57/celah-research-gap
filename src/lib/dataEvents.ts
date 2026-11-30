// A tiny app-wide signal for "the collection data changed", so deep components can ask the
// shell to reload statistics and analyses without threading callbacks through every screen.
const EVENT = "celah:data-changed";

export function emitDataChanged(): void {
  window.dispatchEvent(new Event(EVENT));
}

export function onDataChanged(fn: () => void): () => void {
  window.addEventListener(EVENT, fn);
  return () => window.removeEventListener(EVENT, fn);
}
