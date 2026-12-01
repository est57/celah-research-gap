import type { ReactNode } from "react";

/** Bold (**x**), italic (*x*) and code (`x`) as React elements; everything else stays text. */
function inline(text: string): ReactNode[] {
  return text.split(/(\*\*[^*]+\*\*|\*[^*\s][^*]*\*|`[^`]+`)/g).filter(Boolean).map((part, i) => {
    if (part.startsWith("**") && part.endsWith("**")) return <strong key={i}>{part.slice(2, -2)}</strong>;
    if (part.startsWith("`") && part.endsWith("`")) return <code key={i}>{part.slice(1, -1)}</code>;
    const emphasis = part.startsWith("*") && part.endsWith("*") && part.length !== 1;
    if (emphasis) return <em key={i}>{part.slice(1, -1)}</em>;
    return part;
  });
}

/** A Markdown table: the first row is the header, the dashes row is skipped. */
function AnswerTable({ lines }: { lines: string[] }) {
  const rows = lines.filter((l) => !/^\|[\s:|-]+\|$/.test(l)).map((l) => l.replace(/^\||\|$/g, "").split("|").map((c) => c.trim()));
  const [head, ...body] = rows;
  return (
    <div className="agent-table">
      <table>
        <thead><tr>{head.map((c, j) => <th key={j}>{inline(c)}</th>)}</tr></thead>
        <tbody>{body.map((r, i) => <tr key={i}>{r.map((c, j) => <td key={j}>{inline(c)}</td>)}</tr>)}</tbody>
      </table>
    </div>
  );
}

/** The assistant's answer: paragraphs and numbered or bulleted lists, rendered without HTML. */
export function AgentAnswer({ text }: { text: string }) {
  const blocks = text.split(/\n\s*\n/).map((b) => b.trim()).filter(Boolean);
  return (
    <div className="agent-answer">
      {blocks.map((block, i) => {
        const lines = block.split("\n").map((l) => l.trim()).filter(Boolean);
        if (lines.length >= 2 && lines.every((l) => l.startsWith("|"))) return <AnswerTable key={i} lines={lines} />;
        const numbered = lines.every((l) => /^\d+[.)]\s/.test(l));
        const bullets = lines.every((l) => /^[-*]\s/.test(l));
        if (numbered || bullets) {
          const items = lines.map((l) => l.replace(/^(\d+[.)]|[-*])\s+/, ""));
          const list = items.map((it, j) => <li key={j}>{inline(it)}</li>);
          // A numbered point split from the previous one by a blank line keeps its own number.
          return numbered ? <ol key={i} start={parseInt(lines[0], 10)}>{list}</ol> : <ul key={i}>{list}</ul>;
        }
        if (/^#{1,4}\s/.test(lines[0])) return <h3 key={i}>{inline(lines.join(" ").replace(/^#{1,4}\s+/, ""))}</h3>;
        return <p key={i}>{inline(lines.join(" "))}</p>;
      })}
    </div>
  );
}
