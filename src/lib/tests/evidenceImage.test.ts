import { expect, test } from "vitest";
import type { EvidenceAxis, EvidenceMapData } from "../apiEvidence";
import { evidenceImage, wrap } from "../evidenceImage";

const axis = (id: number, name: string, names: string[]): EvidenceAxis => ({ id, name, kind: "terms", entries: 0, ai: 0, values: names.map((n, i) => ({ id: id * 10 + i, name: n, code: null, terms: [n] })) });

test("the image carries every cell, escapes names and states the coverage", () => {
  const map: EvidenceMapData = {
    documents: 100, both: 80, byAi: 12, onRows: 90, onCols: 85, minCoverage: 0.6, enough: true,
    cells: [[{ observed: 1, expected: 9.5, state: "candidate" }, { observed: 7, expected: 4, state: "filled" }], [{ observed: 1, expected: 1, state: "unsure" }, { observed: 0, expected: 5, state: "irrelevant" }]],
  };
  const image = evidenceImage(map, axis(1, "Metode", ["Survei <a> & \"b\"", "Uji"]), axis(2, "Partisipan", ["Pelajar", "Pasien"]), "Lokasi: Kenya");
  expect(image.text.match(/width="104"/g)).toHaveLength(4);
  expect(image.text).toContain("Survei &lt;a&gt; &amp; &quot;b&quot;");
  expect(image.text).toContain("Lokasi: Kenya");
  expect(image.text).toContain("80");
  expect(image.text).toContain("12 dokumen yang terbaca pada kedua aspek");
  expect(image.text).not.toMatch(/NaN|undefined/);
});

test("categories without a document are named under the table, not drawn", () => {
  const cell = (observed: number) => ({ observed, expected: 1, state: "unsure" as const });
  const map: EvidenceMapData = { documents: 9, both: 5, byAi: 0, onRows: 5, onCols: 5, minCoverage: 0.6, enough: false, cells: [[cell(0), cell(0), cell(0)], [cell(2), cell(0), cell(3)]] };
  const image = evidenceImage(map, axis(1, "Metode", ["Kosong", "Uji"]), axis(2, "Objek", ["Pelajar", "Hampa", "Pasien"]), null);
  expect(image.text.match(/width="104"/g)).toHaveLength(2);
  expect(image.text).toContain("Kosong, Hampa.");
  expect(image.text).toMatch(/>Pasien</);
});

test("wraps at words and keeps every one", () => {
  expect(wrap("Pasien dan tenaga kesehatan", 17)).toEqual(["Pasien dan tenaga", "kesehatan"]);
});
