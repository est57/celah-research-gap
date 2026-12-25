// Turns the positioned text runs of a PDF page into plain lines, with a blank line where
// the layout starts a new block (heading, paragraph gap), so sentences can be told apart.

export interface TextRun {
  str: string;
  /** PDF text matrix; [4] and [5] are the x and y position. */
  transform: number[];
  height: number;
  fontName: string;
  hasEOL: boolean;
}

interface Line {
  text: string;
  y: number;
  height: number;
  font: string;
}

/** Lines in reading order; each takes the height and font of its longest run. */
function toLines(runs: TextRun[]): Line[] {
  const lines: Line[] = [];
  let line: (Line & { longest: number }) | null = null;
  const close = () => {
    if (line && line.text.trim()) lines.push({ text: line.text.replace(/\s+/g, " ").trim(), y: line.y, height: line.height, font: line.font });
    line = null;
  };
  for (const r of runs) {
    const y = r.transform[5];
    // Superscripts and subscripts stay on their line; a real line step is larger.
    if (line && r.str.trim() && Math.abs(y - line.y) > 0.7 * Math.max(line.height, r.height)) close();
    if (!line) {
      if (!r.str.trim()) continue;
      line = { text: "", y, height: r.height, font: r.fontName, longest: 0 };
    }
    line.text += r.str;
    if (r.str.length > line.longest && r.str.trim()) Object.assign(line, { longest: r.str.length, y, height: r.height, font: r.fontName });
    if (r.hasEOL) close();
  }
  close();
  return lines;
}

function startsBlock(prev: Line, next: Line): boolean {
  const step = prev.y - next.y;
  // A step upwards is the next column, where a sentence may simply go on.
  if (step < 0) return false;
  const size = Math.max(prev.height, next.height);
  return step > 1.75 * size || Math.abs(prev.height - next.height) > 0.12 * size || (prev.font !== next.font && prev.text.length < 60 && !/[.,;:-]$/.test(prev.text));
}

export function pageText(runs: TextRun[]): string {
  const lines = toLines(runs);
  return lines.map((l, i) => (i === 0 ? "" : startsBlock(lines[i - 1], l) ? "\n\n" : "\n") + l.text).join("");
}
