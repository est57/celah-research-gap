import { describe, expect, it } from "vitest";
import { numbersNotIn } from "../quoteNumbers";

describe("numbers outside the quote", () => {
  it("reads decimal and thousand separators either way", () => {
    expect(numbersNotIn("AUC 0,862; 112.120 radiograf", "AUC of 0.862 on 112,120 radiographs.")).toEqual([]);
  });
  it("ignores numbers that belong to a name", () => {
    expect(numbersNotIn("DenseNet-121 pada ChestX-ray14, 420 gambar", "We used a network.")).toEqual(["420"]);
  });
  it("names each missing number once and skips single digits", () => {
    expect(numbersNotIn("10 patologi, AUC 0,862 dan 0,862, tiga dari 3", "equivalent on 10 pathologies")).toEqual(["0,862"]);
  });
});
