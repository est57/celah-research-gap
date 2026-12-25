const NUMBER = /\d+(?:[.,]\d+)*/g;
/** A number that is part of a name: ChestX-ray14, DenseNet-121. */
const NAMED = /\p{L}-?\d+(?:[.,]\d+)*/gu;
/** Digits only, so 0,862 matches 0.862 and 112.120 matches 112,120. */
const digits = (n: string) => n.replace(/[.,]/g, "");

/** The numbers in `text` that `quote` does not give. Single digits are left out, since an
 * article often spells them in words. */
export function numbersNotIn(text: string, quote: string): string[] {
  const known = new Set((quote.match(NUMBER) ?? []).map(digits));
  return [...new Set(text.replace(NAMED, " ").match(NUMBER) ?? [])].filter((n) => digits(n).length > 1 && !known.has(digits(n)));
}
