// A document's details with the researcher's note and tags.
import { call } from "./api";

export interface DocDetail {
  id: number;
  title: string;
  authors: string;
  year: number | null;
  sourceName: string | null;
  doi: string | null;
  abstractText: string | null;
  keywords: string | null;
  origin: string;
  note: string;
  tags: string[];
}

export interface TagCount {
  tag: string;
  n: number;
}

export function documentDetail(id: number): Promise<DocDetail | null> {
  return call<DocDetail | null>("document_detail", { id });
}

export function saveDocumentNote(id: number, note: string, tags: string[]): Promise<boolean> {
  return call<boolean>("save_document_note", { id, note, tags });
}

export function documentTags(): Promise<TagCount[]> {
  return call<TagCount[]>("document_tags");
}
