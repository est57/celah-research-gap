import { useEffect, useState } from "react";
import { t, tk } from "../../i18n";
import type { CellOrigin, MatrixRow } from "../../lib/apiMatrix";

const TITLE = { user: tk("Diisi peneliti"), pdf: tk("Diisi AI dari PDF, klik untuk memperbaiki"), ai: tk("Diisi AI dari abstrak, klik untuk memperbaiki"), draft: tk("Draf dari abstrak, klik untuk mengubah") } as const;

interface Props {
  text: string;
  origin: CellOrigin;
  source: MatrixRow["sources"][number];
  label: string;
  onSave(text: string): Promise<boolean>;
}

/** A matrix cell: shows the text, becomes a text area on click and saves on leaving it. */
export function MatrixCell({ text, origin, source, label, onSave }: Props) {
  const [editing, setEditing] = useState(false);
  const [value, setValue] = useState(text);
  useEffect(() => setValue(text), [text]);

  if (editing) {
    const done = () => {
      setEditing(false);
      if (value.trim() !== text.trim()) void onSave(value).then((ok) => !ok && setValue(text));
    };
    return (
      <textarea className="input matrix-input" aria-label={label} autoFocus rows={5} maxLength={2000} value={value}
        onChange={(e) => setValue(e.target.value)} onBlur={done}
        onKeyDown={(e) => { if (e.key === "Escape") { setValue(text); setEditing(false); } }} />
    );
  }
  return (
    <button type="button" className="matrix-text" data-origin={origin} title={source ? `${t(TITLE[origin])}\n"${source.quote}"` : t(TITLE[origin])}
      onClick={() => setEditing(true)}>
      {value || <span className="muted">{t("Kosong, klik untuk mengisi")}</span>}
      {source ? <span className="muted matrix-page">{t("hlm. PDF {n}", { n: source.page })}</span> : null}
    </button>
  );
}
