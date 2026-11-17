import { describe, expect, it } from "vitest";
import { canonicalPreimage, HashError } from "../src/index.js";
import {
  asJson,
  basePreimage,
  caught,
  codeOf,
  withData,
  withField,
  withFields,
} from "./support/inputs.js";

const BAD_ID = "NOT-A-UUID";
const FLOAT = 1.5; // FloatNotAllowed
const BIG = 2 ** 53; // IntegerOutOfRange
const LONE = "\ud800"; // InvalidString
const DUP = { "\u00e9": 1, "e\u0301": 2 }; // DuplicateKeyAfterNormalization

describe("check order: document_id, op with data, integers, data, strings (HTS-3.7)", () => {
  it("a bad document_id wins over a delete that carries data", () => {
    expect(codeOf(basePreimage({ document_id: BAD_ID, op: "delete", data: { a: 1 } }))).toBe(
      "InvalidDocumentId",
    );
  });

  it("a bad document_id wins over a put without data", () => {
    expect(codeOf(basePreimage({ document_id: BAD_ID, op: "put", data: null }))).toBe(
      "InvalidDocumentId",
    );
  });

  it("a bad document_id wins over a bad integer, bad data and a bad string", () => {
    expect(
      codeOf(basePreimage({ document_id: BAD_ID, v: BIG, data: { a: FLOAT }, ledger: LONE })),
    ).toBe("InvalidDocumentId");
  });

  it("a lone surrogate in document_id is InvalidDocumentId, not InvalidString", () => {
    expect(codeOf(basePreimage({ document_id: LONE }))).toBe("InvalidDocumentId");
  });

  it("DataOnDelete wins over a bad integer", () => {
    expect(codeOf(basePreimage({ op: "delete", data: { a: 1 }, v: FLOAT }))).toBe("DataOnDelete");
  });

  it("MissingDataOnPut wins over a bad integer", () => {
    expect(codeOf(basePreimage({ op: "put", data: null, seq: BIG }))).toBe("MissingDataOnPut");
  });

  it("DataOnDelete wins over a float inside the data", () => {
    expect(codeOf(basePreimage({ op: "delete", data: { a: FLOAT } }))).toBe("DataOnDelete");
  });

  it("DataOnDelete wins over a bad string", () => {
    expect(codeOf(basePreimage({ op: "delete", data: { a: 1 }, ledger: LONE }))).toBe(
      "DataOnDelete",
    );
  });

  it("a bad integer wins over a bad value in data", () => {
    expect(codeOf(basePreimage({ v: BIG, data: { a: FLOAT } }))).toBe("IntegerOutOfRange");
    expect(codeOf(basePreimage({ v: FLOAT, data: { a: BIG } }))).toBe("FloatNotAllowed");
    expect(codeOf(basePreimage({ version: BIG, data: { a: LONE } }))).toBe("IntegerOutOfRange");
  });

  it("a bad integer wins over a bad header string", () => {
    expect(codeOf(basePreimage({ block_height: FLOAT, ledger: LONE }))).toBe("FloatNotAllowed");
  });

  it("a bad value in data wins over a bad header string", () => {
    expect(codeOf(basePreimage({ data: { a: FLOAT }, ledger: LONE }))).toBe("FloatNotAllowed");
    expect(codeOf(basePreimage({ data: { a: BIG }, table: LONE }))).toBe("IntegerOutOfRange");
    expect(codeOf(basePreimage({ data: { a: LONE }, ledger: "ok" }))).toBe("InvalidString");
    expect(codeOf(basePreimage({ data: DUP, ledger: LONE }))).toBe(
      "DuplicateKeyAfterNormalization",
    );
  });

  it("with only a bad header string, InvalidString is raised", () => {
    expect(codeOf(basePreimage({ ledger: LONE }))).toBe("InvalidString");
  });
});

describe("check order among v, seq, block_height, version (HTS-3.7)", () => {
  const fields = ["v", "seq", "block_height", "version"] as const;
  for (let i = 0; i < fields.length; i++) {
    for (let j = i + 1; j < fields.length; j++) {
      const first = fields[i] as string;
      const second = fields[j] as string;
      it(`${first} is checked before ${second}`, () => {
        const floatFirst = withFields({ [first]: FLOAT, [second]: BIG });
        const bigFirst = withFields({ [first]: BIG, [second]: FLOAT });
        expect(codeOf(floatFirst)).toBe("FloatNotAllowed");
        expect(codeOf(bigFirst)).toBe("IntegerOutOfRange");
      });
    }
  }

  it("a later integer is only reached when the earlier ones are fine", () => {
    expect(codeOf(withField("version", FLOAT))).toBe("FloatNotAllowed");
  });
});

describe("check order inside data: sorted keys, depth first (HTS-3.7)", () => {
  it("follows sorted key order, not insertion order", () => {
    expect(codeOf(withData({ a: LONE, b: FLOAT }))).toBe("InvalidString");
    expect(codeOf(withData({ b: FLOAT, a: LONE }))).toBe("InvalidString");
    expect(codeOf(withData({ a: FLOAT, b: LONE }))).toBe("FloatNotAllowed");
    expect(codeOf(withData({ b: LONE, a: FLOAT }))).toBe("FloatNotAllowed");
  });

  it("sorts by UTF-16 code unit, so B comes before a", () => {
    expect(codeOf(withData({ a: BIG, B: FLOAT }))).toBe("FloatNotAllowed");
    expect(codeOf(withData({ a: FLOAT, B: BIG }))).toBe("IntegerOutOfRange");
  });

  it("goes into a nested value before the next sibling key", () => {
    expect(codeOf(withData({ a: { z: FLOAT }, b: BIG }))).toBe("FloatNotAllowed");
    expect(codeOf(withData({ a: { z: BIG }, b: FLOAT }))).toBe("IntegerOutOfRange");
    expect(codeOf(withData({ b: FLOAT, a: [{ z: BIG }] }))).toBe("IntegerOutOfRange");
  });

  it("walks arrays in order", () => {
    expect(codeOf(withData([1, FLOAT, BIG]))).toBe("FloatNotAllowed");
    expect(codeOf(withData([1, BIG, FLOAT]))).toBe("IntegerOutOfRange");
  });

  it("finds duplicate keys before descending into any value of the same object", () => {
    expect(codeOf(withData({ a: FLOAT, ...DUP }))).toBe("DuplicateKeyAfterNormalization");
    expect(codeOf(withData({ ...DUP, a: LONE }))).toBe("DuplicateKeyAfterNormalization");
    expect(codeOf(withData({ ...DUP, a: BIG }))).toBe("DuplicateKeyAfterNormalization");
  });

  it("finds a duplicate in a sibling reached first, before a later float", () => {
    expect(codeOf(withData({ a: DUP, b: FLOAT }))).toBe("DuplicateKeyAfterNormalization");
  });

  it("reaches a float in an earlier sibling before a duplicate in a later one", () => {
    expect(codeOf(withData({ a: FLOAT, b: DUP }))).toBe("FloatNotAllowed");
  });

  // Design: each key is scanned for surrogates before the object's keys are
  // compared, so a bad key is reported before any value is visited.
  it("reports a lone surrogate in a key before visiting values", () => {
    expect(codeOf(withData({ a: FLOAT, [LONE]: 1 }))).toBe("InvalidString");
  });
});

describe("values outside the Json type (design T7)", () => {
  const cases: Array<[string, unknown]> = [
    ["undefined in an object", { a: undefined }],
    ["undefined in an array", [undefined]],
    ["a bigint in an object", { a: 1n }],
    ["a bigint in an array", [1n]],
    ["a function in an object", { a: () => 1 }],
    ["a symbol in an object", { a: Symbol("x") }],
    ["a bigint as the whole data", 1n],
  ];
  for (const [name, data] of cases) {
    it(`${name} throws TypeError, not HashError`, () => {
      const error = caught(() => canonicalPreimage(withData(asJson(data))));
      expect(error).toBeInstanceOf(TypeError);
      expect(error).not.toBeInstanceOf(HashError);
    });
  }

  it("the first failure in sorted order wins: a float before undefined", () => {
    expect(codeOf(withData(asJson({ a: FLOAT, b: undefined })))).toBe("FloatNotAllowed");
  });

  it("the first failure in sorted order wins: undefined before a float", () => {
    const error = caught(() => canonicalPreimage(withData(asJson({ a: undefined, b: FLOAT }))));
    expect(error).toBeInstanceOf(TypeError);
  });
});
