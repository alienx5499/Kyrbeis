import { describe, expect, it } from "vitest";
import { canonicalPreimage, HashError } from "../src/index.js";
import {
  basePreimage,
  caught,
  codeOf,
  textOf,
  withData,
  withField,
  withMetaField,
} from "./support/inputs.js";

const MAX = 2 ** 53 - 1; // 9007199254740991
const HEADER_INTS = ["v", "seq", "block_height", "version"] as const;
const HEADER_STRINGS = ["ledger", "table"] as const;

describe("HashError (HTS-2.3)", () => {
  it("is an Error named HashError with a readonly code", () => {
    const error = caught(() => canonicalPreimage(withData({ rate: 18.5 })));
    expect(error).toBeInstanceOf(Error);
    expect(error).toBeInstanceOf(HashError);
    expect((error as HashError).name).toBe("HashError");
    expect((error as HashError).code).toBe("FloatNotAllowed");
  });
});

describe("one test per error code (HTS-8.1)", () => {
  it("FloatNotAllowed: 18.5 in data", () => {
    expect(codeOf(withData({ rate: 18.5 }))).toBe("FloatNotAllowed");
  });

  it("IntegerOutOfRange: 2^53 in data", () => {
    expect(codeOf(withData({ n: 2 ** 53 }))).toBe("IntegerOutOfRange");
  });

  it("InvalidDocumentId: an uppercase UUID (HTS-4.4)", () => {
    expect(codeOf(basePreimage({ document_id: "0192000A-0000-7000-8000-00000000000B" }))).toBe(
      "InvalidDocumentId",
    );
  });

  it("DataOnDelete: delete with data (HTS-4.5)", () => {
    expect(codeOf(basePreimage({ op: "delete", data: { a: 1 } }))).toBe("DataOnDelete");
  });

  it("MissingDataOnPut: put with null data (HTS-4.6)", () => {
    expect(codeOf(basePreimage({ op: "put", data: null }))).toBe("MissingDataOnPut");
  });

  it("DuplicateKeyAfterNormalization: precomposed and decomposed e-acute (HTS-3.4)", () => {
    expect(codeOf(withData({ "\u00e9": 1, "e\u0301": 2 }))).toBe("DuplicateKeyAfterNormalization");
  });

  it("InvalidString: an unpaired high surrogate in a value (HTS-3.6)", () => {
    expect(codeOf(withData({ a: "x\ud800y" }))).toBe("InvalidString");
  });
});

describe("document_id (HTS-4.4)", () => {
  const rejected: Array<[string, string]> = [
    ["empty", ""],
    ["uppercase hex digits", "0192000A-0000-7000-8000-00000000000B"],
    ["no hyphens", "01920000000070008000000000000001"],
    ["braces", "{01920000-0000-7000-8000-000000000001}"],
    ["urn prefix", "urn:uuid:01920000-0000-7000-8000-000000000001"],
    ["trailing space", "01920000-0000-7000-8000-000000000001 "],
    ["one digit short", "01920000-0000-7000-8000-00000000001"],
    ["one digit long", "01920000-0000-7000-8000-0000000000011"],
    ["non-hex letter", "0192000g-0000-7000-8000-000000000001"],
    ["wrong hyphen place", "0192000-00000-7000-8000-000000000001"],
  ];
  for (const [name, id] of rejected) {
    it(`rejects ${name}`, () => {
      expect(codeOf(basePreimage({ document_id: id }))).toBe("InvalidDocumentId");
    });
  }

  it("accepts lowercase hex letters", () => {
    expect(() =>
      canonicalPreimage(basePreimage({ document_id: "0192000a-0000-7000-8000-00000000000b" })),
    ).not.toThrow();
  });

  it("accepts the nil UUID and the all-f UUID, as Rust does", () => {
    for (const id of [
      "00000000-0000-0000-0000-000000000000",
      "ffffffff-ffff-ffff-ffff-ffffffffffff",
    ]) {
      expect(() => canonicalPreimage(basePreimage({ document_id: id }))).not.toThrow();
    }
  });
});

describe("op and data (HTS-4.5, HTS-4.6)", () => {
  it("delete with falsy data is still DataOnDelete", () => {
    for (const data of [0, false, "", [], {}]) {
      expect(codeOf(basePreimage({ op: "delete", data }))).toBe("DataOnDelete");
    }
  });

  it("delete with null data is accepted", () => {
    expect(() => canonicalPreimage(basePreimage({ op: "delete", data: null }))).not.toThrow();
  });

  it("put with falsy but non-null data is accepted", () => {
    for (const data of [0, false, "", [], {}]) {
      expect(() => canonicalPreimage(basePreimage({ op: "put", data }))).not.toThrow();
    }
  });
});

describe("integers: the 2^53 boundary (HTS-4.2, HTS-4.3)", () => {
  it("accepts 2^53 - 1 and its negative in data", () => {
    expect(textOf(withData({ n: MAX }))).toContain('"data":{"n":9007199254740991}');
    expect(textOf(withData({ n: -MAX }))).toContain('"data":{"n":-9007199254740991}');
  });

  for (const field of HEADER_INTS) {
    it(`rejects a negative ${field} with IntegerOutOfRange, as Rust's unsigned field does`, () => {
      expect(codeOf(withField(field, -1))).toBe("IntegerOutOfRange");
      expect(codeOf(withField(field, -MAX))).toBe("IntegerOutOfRange");
      expect(textOf(withField(field, 0))).toContain(`"${field}":0`);
    });
  }

  for (const field of ["seq", "block_height", "version"]) {
    it(`accepts 2^53 - 1 in ${field}`, () => {
      expect(textOf(withField(field, MAX))).toContain(`"${field}":9007199254740991`);
    });
  }

  it("accepts v up to 2^32 - 1 and rejects 2^32, as Rust's u32 does", () => {
    expect(textOf(withField("v", 2 ** 32 - 1))).toContain('"v":4294967295');
    expect(codeOf(withField("v", 2 ** 32))).toBe("IntegerOutOfRange");
  });

  it("throws TypeError for an op other than put or delete", () => {
    expect(() => canonicalPreimage(withField("op", "update"))).toThrow(TypeError);
  });

  it("rejects 2^53 and -2^53 in data with IntegerOutOfRange", () => {
    expect(codeOf(withData({ n: 2 ** 53 }))).toBe("IntegerOutOfRange");
    expect(codeOf(withData({ n: -(2 ** 53) }))).toBe("IntegerOutOfRange");
  });

  // proves HTS-4.2, HTS-4.3
  it("rejects 2^53 and accepts 2^53 - 1 in one data object", () => {
    expect(codeOf(withData({ n: 2 ** 53 }))).toBe("IntegerOutOfRange");
    expect(textOf(withData({ n: 2 ** 53 - 1 }))).toContain('"data":{"n":9007199254740991}');
  });

  it("rejects far larger integers with IntegerOutOfRange, not FloatNotAllowed", () => {
    expect(codeOf(withData({ n: 2 ** 53 + 2 }))).toBe("IntegerOutOfRange");
    expect(codeOf(withData({ n: 1e300 }))).toBe("IntegerOutOfRange");
    expect(codeOf(withData({ n: Number.MAX_VALUE }))).toBe("IntegerOutOfRange");
    expect(codeOf(withData({ n: -Number.MAX_VALUE }))).toBe("IntegerOutOfRange");
  });

  it("rejects 2^53 inside nested arrays and objects", () => {
    expect(codeOf(withData({ a: [1, { b: [2 ** 53] }] }))).toBe("IntegerOutOfRange");
  });

  for (const field of HEADER_INTS) {
    it(`rejects 2^53 and -2^53 in ${field} with IntegerOutOfRange`, () => {
      expect(codeOf(withField(field, 2 ** 53))).toBe("IntegerOutOfRange");
      expect(codeOf(withField(field, -(2 ** 53)))).toBe("IntegerOutOfRange");
    });
  }
});

describe("numbers that are not integers (HTS-4.1)", () => {
  const floats: Array<[string, number]> = [
    ["18.5", 18.5],
    ["0.1", 0.1],
    ["-0", -0],
    ["NaN", Number.NaN],
    ["Infinity", Number.POSITIVE_INFINITY],
    ["-Infinity", Number.NEGATIVE_INFINITY],
    ["the smallest positive double", Number.MIN_VALUE],
    ["Number.EPSILON", Number.EPSILON],
  ];
  for (const [name, n] of floats) {
    it(`rejects ${name} in data`, () => {
      expect(codeOf(withData({ n }))).toBe("FloatNotAllowed");
      expect(codeOf(withData([n]))).toBe("FloatNotAllowed");
    });
    for (const field of HEADER_INTS) {
      it(`rejects ${name} in ${field}`, () => {
        expect(codeOf(withField(field, n))).toBe("FloatNotAllowed");
      });
    }
  }

  it("rejects -0 nested inside arrays", () => {
    expect(codeOf(withData({ a: [[-0]] }))).toBe("FloatNotAllowed");
  });

  it("accepts 0 and writes it as 0", () => {
    expect(textOf(withData({ n: 0 }))).toContain('"data":{"n":0}');
  });

  // Known difference (HTS-4): JavaScript cannot tell 1.0 from 1.
  it("accepts an integer-valued float such as 1.0 and writes it as 1", () => {
    expect(1.0).toBe(1);
    expect(textOf(withData({ n: 1.0 }))).toContain('"data":{"n":1}');
    expect(textOf(withData({ n: 5e2 }))).toContain('"data":{"n":500}');
  });
});

describe("InvalidString (HTS-3.6)", () => {
  const lonely: Array<[string, string]> = [
    ["a high surrogate", "x\ud800y"],
    ["a low surrogate", "x\udc00y"],
    ["a high surrogate at the end", "x\ud83d"],
    ["a low surrogate at the start", "\ude00x"],
    ["a high surrogate before a non-surrogate", "\ud83dA"],
    ["a reversed pair", "\ude00\ud83d"],
    ["two high surrogates", "\ud83d\ud83d"],
  ];
  for (const [name, s] of lonely) {
    it(`rejects ${name} in a value`, () => {
      expect(codeOf(withData({ a: s }))).toBe("InvalidString");
      expect(codeOf(withData([s]))).toBe("InvalidString");
    });
    it(`rejects ${name} in a key`, () => {
      expect(codeOf(withData({ [s]: 1 }))).toBe("InvalidString");
    });
  }

  for (const field of HEADER_STRINGS) {
    it(`rejects an unpaired high surrogate in ${field}`, () => {
      expect(codeOf(withField(field, "a\ud800"))).toBe("InvalidString");
    });
    it(`rejects an unpaired low surrogate in ${field}`, () => {
      expect(codeOf(withField(field, "\udc00a"))).toBe("InvalidString");
    });
  }

  for (const field of ["actor", "at", "reason"] as const) {
    it(`rejects unpaired surrogates in meta.${field}`, () => {
      expect(codeOf(withMetaField(field, "a\ud800"))).toBe("InvalidString");
      expect(codeOf(withMetaField(field, "\udc00a"))).toBe("InvalidString");
    });
  }

  it("accepts a well-formed surrogate pair (U+1F600)", () => {
    expect(textOf(withData({ a: "\u{1f600}" }))).toContain('"data":{"a":"\u{1f600}"}');
  });
});

describe("DuplicateKeyAfterNormalization (HTS-3.4)", () => {
  it("rejects a pair of keys that differ only in Unicode form", () => {
    expect(codeOf(withData({ "e\u0301": 1, "\u00e9": 2 }))).toBe("DuplicateKeyAfterNormalization");
  });

  it("rejects a duplicate in a nested object", () => {
    expect(codeOf(withData({ a: { b: [{ "\u00e9": 1, "e\u0301": 2 }] } }))).toBe(
      "DuplicateKeyAfterNormalization",
    );
  });

  it("rejects a duplicate hidden among other keys", () => {
    expect(codeOf(withData({ a: 1, "\u00e9": 2, z: 3, "e\u0301": 4 }))).toBe(
      "DuplicateKeyAfterNormalization",
    );
  });

  it("rejects Hangul jamo that compose to the same syllable as a key", () => {
    expect(codeOf(withData({ "\u1100\u1161": 1, "\uac00": 2 }))).toBe(
      "DuplicateKeyAfterNormalization",
    );
  });

  it("accepts keys that differ before normalisation and stay different after", () => {
    expect(() => canonicalPreimage(withData({ e: 1, "\u00e9": 2, "e\u0300": 3 }))).not.toThrow();
  });
});
