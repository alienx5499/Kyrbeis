// Writes a small ledger through the API and issues one digest (K4 stack).
// Reads KYRBEIS_API_URL and KYRBEIS_API_TOKEN; prints the ledger id only.
import { randomUUID } from "node:crypto";

const base = process.env.KYRBEIS_API_URL;
const token = process.env.KYRBEIS_API_TOKEN;
if (!base || !token) {
  console.error("KYRBEIS_API_URL and KYRBEIS_API_TOKEN must be set");
  process.exit(1);
}

async function call(method, path, body) {
  const res = await fetch(base + path, {
    method,
    headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`${method} ${path} failed with status ${res.status}`);
  return res.json();
}

const { id } = await call("POST", "/ledgers", { name: "tamper-hunt" });
await call("POST", `/ledgers/${id}/tables`, { name: "facts" });
for (let block = 0; block < 3; block += 1) {
  const writes = [0, 1].map((n) => ({
    table: "facts",
    document_id: randomUUID(),
    op: "put",
    data: { block, n },
    actor: "tamper-hunt-seed",
  }));
  await call("POST", `/ledgers/${id}/blocks`, { writes });
}
await call("POST", `/ledgers/${id}/digests`, {});
console.log(id);
