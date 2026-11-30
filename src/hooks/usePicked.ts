import { useState } from "react";

/** A set of chosen row keys with add, remove and clear, for table checkboxes. */
export function usePicked() {
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const onPick = (keys: string[], on: boolean) =>
    setPicked((prev) => {
      const next = new Set(prev);
      keys.forEach((k) => (on ? next.add(k) : next.delete(k)));
      return next;
    });
  return { picked, onPick, clear: () => setPicked(new Set()) };
}
