// Word-run overlap check (K6.5). Lowercases and splits on whitespace.
const words = (text) => text.toLowerCase().split(/\s+/).filter(Boolean);

// Returns the first run of `n` words of `a` that also appears in `b`, or null.
export function sharedRun(a, b, n) {
  const wa = words(a);
  const wb = words(b);
  const grams = new Set();
  for (let i = 0; i + n <= wb.length; i++) grams.add(wb.slice(i, i + n).join(" "));
  for (let i = 0; i + n <= wa.length; i++) {
    const gram = wa.slice(i, i + n).join(" ");
    if (grams.has(gram)) return gram;
  }
  return null;
}
