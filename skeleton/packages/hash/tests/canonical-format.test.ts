import { describe, expect, it } from "vitest";
import { canonicalPreimage } from "../src/index.js";
import { hexToBytes } from "./support/vectors.js";
import { basePreimage, textOf, withData, withMetaField } from "./support/inputs.js";

// Hand-written pieces of the expected output for `basePreimage`. Only the
// data text varies; field order is written out in full on purpose.
const HEAD = '{"block_height":0,"data":';
const TAIL =
  ',"document_id":"01920000-0000-7000-8000-000000000001","ledger":"demo",' +
  '"meta":{"actor":"clerk-1","at":"2026-11-01T00:00:00Z","reason":null},' +
  '"op":"put","seq":0,"table":"invoices","v":1,"version":0}';

/** Expected output when the data's canonical text is `dataText`. */
function around(dataText: string): string {
  return HEAD + dataText + TAIL;
}

function containsBytes(hay: Uint8Array, needle: Uint8Array): boolean {
  outer: for (let i = 0; i + needle.length <= hay.length; i++) {
    for (let j = 0; j < needle.length; j++) {
      if (hay[i + j] !== needle[j]) continue outer;
    }
    return true;
  }
  return false;
}

describe("whole-output shape (HTS-3.1)", () => {
  it("writes a base put exactly, with sorted keys and no whitespace", () => {
    expect(textOf(basePreimage())).toBe(around("{}"));
  });

  it("returns a Uint8Array holding the UTF-8 of the text", () => {
    const bytes = canonicalPreimage(withData({ k: "caf\u00e9" }));
    expect(bytes).toBeInstanceOf(Uint8Array);
    expect(bytes).toEqual(new TextEncoder().encode(around('{"k":"caf\u00e9"}')));
    expect(containsBytes(bytes, hexToBytes("636166c3a9"))).toBe(true); // "café" in UTF-8
  });

  it("writes no whitespace anywhere", () => {
    expect(textOf(withData({ a: [1, { b: 2 }], c: null }))).not.toMatch(/\s/);
  });

  it("writes data null for a delete", () => {
    const text = textOf(basePreimage({ op: "delete", data: null, version: 1, seq: 1 }));
    expect(text).toBe(
      '{"block_height":0,"data":null,"document_id":"01920000-0000-7000-8000-000000000001",' +
        '"ledger":"demo","meta":{"actor":"clerk-1","at":"2026-11-01T00:00:00Z","reason":null},' +
        '"op":"delete","seq":1,"table":"invoices","v":1,"version":1}',
    );
  });

  it("keeps meta.reason null as null and writes a string reason as a string", () => {
    expect(textOf(basePreimage())).toContain('"reason":null');
    expect(textOf(withMetaField("reason", "typo"))).toContain('"reason":"typo"');
  });

  it("does not depend on the key order of the input object", () => {
    const shuffled = {
      data: {},
      version: 0,
      op: "put",
      meta: { at: "2026-11-01T00:00:00Z", reason: null, actor: "clerk-1" },
      table: "invoices",
      document_id: "01920000-0000-7000-8000-000000000001",
      block_height: 0,
      seq: 0,
      ledger: "demo",
      v: 1,
    } as const;
    const text = new TextDecoder().decode(canonicalPreimage({ ...shuffled }));
    expect(text).toBe(around("{}"));
  });
});

describe("fixed field order equals the sorted key names (design: Canonical writer)", () => {
  const sortedTop = [
    "block_height",
    "data",
    "document_id",
    "ledger",
    "meta",
    "op",
    "seq",
    "table",
    "v",
    "version",
  ];

  it("the ten top-level keys come out in sorted order", () => {
    const keys = Object.keys(JSON.parse(textOf(basePreimage())) as object);
    expect(keys).toEqual(sortedTop);
    expect(keys).toEqual([...keys].sort());
  });

  it("the three meta keys come out in sorted order", () => {
    const parsed = JSON.parse(textOf(basePreimage())) as { meta: object };
    const keys = Object.keys(parsed.meta);
    expect(keys).toEqual(["actor", "at", "reason"]);
    expect(keys).toEqual([...keys].sort());
  });

  it("the same order holds for a delete", () => {
    const text = textOf(basePreimage({ op: "delete", data: null }));
    expect(Object.keys(JSON.parse(text) as object)).toEqual(sortedTop);
  });
});

describe("key order is UTF-16 code units (HTS-3.2, HTS-8.2)", () => {
  it("sorts U+1F600 before U+E000", () => {
    // U+1F600 is the pair D83D DE00, so it sorts below E000. Code point
    // order would give the opposite.
    const text = textOf(withData({ "\ue000": 1, "\u{1f600}": 2 }));
    expect(text).toBe(around('{"\u{1f600}":2,"\ue000":1}'));
    expect(text.indexOf("\u{1f600}")).toBeLessThan(text.indexOf("\ue000"));
  });

  it("gives the same order whichever key was inserted first", () => {
    const text = textOf(withData({ "\u{1f600}": 2, "\ue000": 1 }));
    expect(text).toBe(around('{"\u{1f600}":2,"\ue000":1}'));
  });

  it("orders ASCII keys by code unit: empty, digits, upper case, lower case, prefix first", () => {
    const text = textOf(withData({ b: 1, B: 2, a: 3, aa: 4, "": 5, "10": 6, "9": 7 }));
    expect(text).toBe(around('{"":5,"10":6,"9":7,"B":2,"a":3,"aa":4,"b":1}'));
  });

  it("sorts keys of nested objects too", () => {
    const text = textOf(withData({ z: { y: 1, x: [{ d: 1, c: 2 }] }, a: 0 }));
    expect(text).toBe(around('{"a":0,"z":{"x":[{"c":2,"d":1}],"y":1}}'));
  });

  it("sorts after normalising: decomposed e-acute becomes U+00E9 and sorts after f", () => {
    // Un-normalised, "e\u0301" would sort before "f".
    const text = textOf(withData({ "e\u0301": 1, f: 2 }));
    expect(text).toBe(around('{"f":2,"\u00e9":1}'));
  });
});

describe("string escapes follow JSON.stringify and Rust (HTS-3.5, HTS-8.2)", () => {
  // [name, string, the JSON text of that string]
  const cases: Array<[string, string, string]> = [
    ["tab", "\t", '"\\t"'],
    ["newline", "\n", '"\\n"'],
    ["carriage return", "\r", '"\\r"'],
    ["backspace", "\b", '"\\b"'],
    ["form feed", "\f", '"\\f"'],
    ["U+001F", "\u001f", '"\\u001f"'],
    ["U+0000", "\u0000", '"\\u0000"'],
    ["U+0001", "\u0001", '"\\u0001"'],
    ["U+000B", "\u000b", '"\\u000b"'],
    ["U+001B (lower-case hex digit)", "\u001b", '"\\u001b"'],
    ["double quote", '"', '"\\""'],
    ["backslash", "\\", '"\\\\"'],
    ["slash, raw", "/", '"/"'],
    ["space, raw", " ", '" "'],
    ["U+007F, raw", "\u007f", '"\u007f"'],
    ["U+2028, raw", "\u2028", '"\u2028"'],
    ["U+1F600, raw", "\u{1f600}", '"\u{1f600}"'],
    ["a mix", 'a"b\\c\nd/e', '"a\\"b\\\\c\\nd/e"'],
  ];

  for (const [name, value, json] of cases) {
    it(`value: ${name}`, () => {
      expect(textOf(withData({ s: value }))).toBe(around(`{"s":${json}}`));
    });
    it(`key: ${name}`, () => {
      expect(textOf(withData({ [value]: 1 }))).toBe(around(`{${json}:1}`));
    });
  }

  it("escapes header strings the same way", () => {
    const text = textOf(basePreimage({ ledger: 'a"b\\c\nd' }));
    expect(text).toContain('"ledger":"a\\"b\\\\c\\nd"');
  });

  it("writes a Devanagari word raw, as UTF-8 bytes", () => {
    const word = "\u0928\u092e\u0938\u094d\u0924\u0947"; // namaste
    const bytes = canonicalPreimage(withData({ w: word }));
    expect(new TextDecoder().decode(bytes)).toBe(around(`{"w":"${word}"}`));
    // 22 + न म स ् त े + 22, each letter three bytes
    const expected = hexToBytes("22e0a4a8e0a4aee0a4b8e0a58de0a4a4e0a58722");
    expect(containsBytes(bytes, expected)).toBe(true);
    expect(textOf(withData({ w: word }))).not.toContain("\\u0928");
  });
});

describe("NFC normalisation (HTS-3.3)", () => {
  it("normalises a string value in data", () => {
    expect(textOf(withData({ s: "e\u0301" }))).toBe(around('{"s":"\u00e9"}'));
  });

  it("normalises a key in data", () => {
    expect(textOf(withData({ "e\u0301": 1 }))).toBe(around('{"\u00e9":1}'));
  });

  it("normalises strings inside arrays and nested objects", () => {
    expect(textOf(withData({ a: ["e\u0301", { "n\u0303": "o\u0308" }] }))).toBe(
      around('{"a":["\u00e9",{"\u00f1":"\u00f6"}]}'),
    );
  });

  it("gives equal bytes for NFD and NFC input", () => {
    const nfd = canonicalPreimage(withData({ "cafe\u0301": "cafe\u0301" }));
    const nfc = canonicalPreimage(withData({ "caf\u00e9": "caf\u00e9" }));
    expect(nfd).toEqual(nfc);
  });

  it("composes the ANGSTROM SIGN and Hangul jamo", () => {
    expect(textOf(withData({ s: "\u212b" }))).toBe(around('{"s":"\u00c5"}'));
    expect(textOf(withData({ s: "\u1100\u1161" }))).toBe(around('{"s":"\uac00"}'));
  });

  it("uses NFC, not NFKC: a ligature stays as it is", () => {
    expect(textOf(withData({ s: "\ufb01" }))).toBe(around('{"s":"\ufb01"}'));
  });

  it("leaves already-composed text unchanged", () => {
    expect(textOf(withData({ s: "caf\u00e9" }))).toBe(around('{"s":"caf\u00e9"}'));
  });

  it("normalises every header string", () => {
    const input = basePreimage({
      ledger: "cafe\u0301",
      table: "tabl\u0065\u0301",
      meta: { actor: "Ame\u0301lie", at: "2026-11-01T00:00:00Z", reason: "re\u0301sume\u0301" },
    });
    expect(textOf(input)).toBe(
      '{"block_height":0,"data":{},"document_id":"01920000-0000-7000-8000-000000000001",' +
        '"ledger":"caf\u00e9","meta":{"actor":"Am\u00e9lie","at":"2026-11-01T00:00:00Z",' +
        '"reason":"r\u00e9sum\u00e9"},"op":"put","seq":0,"table":"tabl\u00e9","v":1,"version":0}',
    );
  });
});

describe("values and numbers (HTS-3.1, HTS-4.3)", () => {
  it("writes scalars and empty containers", () => {
    expect(textOf(withData(0))).toBe(around("0"));
    expect(textOf(withData(false))).toBe(around("false"));
    expect(textOf(withData(true))).toBe(around("true"));
    expect(textOf(withData(""))).toBe(around('""'));
    expect(textOf(withData([]))).toBe(around("[]"));
    expect(textOf(withData({}))).toBe(around("{}"));
    expect(textOf(withData({ n: null }))).toBe(around('{"n":null}'));
  });

  it("keeps array order, including nested arrays", () => {
    expect(textOf(withData({ a: [3, [2, 1], { b: [] }, "x", null, true] }))).toBe(
      around('{"a":[3,[2,1],{"b":[]},"x",null,true]}'),
    );
  });

  it("writes integers as plain decimal, with no plus sign, point or exponent", () => {
    const data = { a: 0, b: -5, c: 1000, d: 100000, e: 9007199254740991, f: -9007199254740991 };
    expect(textOf(withData(data))).toBe(
      around('{"a":0,"b":-5,"c":1000,"d":100000,"e":9007199254740991,"f":-9007199254740991}'),
    );
  });

  it("writes large header integers as plain decimal", () => {
    const text = textOf(
      basePreimage({ v: 2, seq: 9007199254740991, block_height: 4294967296, version: 123456789 }),
    );
    expect(text).toBe(
      '{"block_height":4294967296,"data":{},"document_id":"01920000-0000-7000-8000-000000000001",' +
        '"ledger":"demo","meta":{"actor":"clerk-1","at":"2026-11-01T00:00:00Z","reason":null},' +
        '"op":"put","seq":9007199254740991,"table":"invoices","v":2,"version":123456789}',
    );
  });

  it("writes money as the decimal string it is given, and basis points as integers", () => {
    expect(textOf(withData({ total_paisa: "11800000", cgst_bp: 900 }))).toBe(
      around('{"cgst_bp":900,"total_paisa":"11800000"}'),
    );
  });
});
