import { describe, expect, it } from "vitest";
import { pageText, type TextRun } from "../pdfLines";

const run = (str: string, y: number, height = 10, fontName = "body", hasEOL = true): TextRun => ({ str, transform: [height, 0, 0, height, 50, y], height, fontName, hasEOL });

describe("pageText", () => {
  it("keeps lines of a paragraph together and sets headings and gaps apart", () => {
    expect(pageText([
      run("Limitations", 700, 14, "bold"), run("First line of", 680), run("the paragraph.", 668), run("After a gap.", 640),
    ])).toBe("Limitations\n\nFirst line of\nthe paragraph.\n\nAfter a gap.");
  });

  it("continues a sentence in the next column and keeps superscripts on their line", () => {
    expect(pageText([
      run("ends here", 100), run("and goes on", 700, 10, "body", false), run("2", 704, 6, "body", false), run(" there.", 700),
    ])).toBe("ends here\nand goes on2 there.");
    expect(pageText([])).toBe("");
  });
});
