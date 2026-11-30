// Themes from the researcher's own uploaded literature, placed against the collection.

export interface TermUse {
  term: string;
  /** Uploaded documents with the term. */
  own: number;
  /** Collection documents with the term. */
  collection: number;
}

export interface ThemeLink {
  keyword: string;
  docs: number;
  together: number;
  expected: number;
}

export interface ThemeFit {
  id: number;
  name: string;
  documents: number;
  terms: TermUse[];
  collectionDocs: number;
  collectionTotal: number;
  recentShare: number;
  links: ThemeLink[];
}
