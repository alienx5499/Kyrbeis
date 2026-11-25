<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/2a126fac-1adf-4213-87c2-8128c0923a0f">
    <img src="https://github.com/user-attachments/assets/652902bc-0535-4db7-a315-08615803b48a" alt="Kyrbeis logo: a stone pillar with three carved lines, a chisel and an amber wax seal on its capstone" width="140" height="202">
  </picture>
  <br>
  Kyrbeis
</h1>

<p align="center"><b>Change a stored row, even as the database admin, and Kyrbeis names the exact row.</b></p>

<p align="center"><a href="https://github.com/alienx5499/Kyrbeis/actions/workflows/ci.yml"><img src="https://github.com/alienx5499/Kyrbeis/actions/workflows/ci.yml/badge.svg" alt="CI"></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2a55bd?style=flat-square" alt="MIT license"></a></p>

![A night quarry where a small skeleton crew carves records into a tall stone pillar by lantern light, with an amber wax seal on the capstone](https://github.com/user-attachments/assets/6220ac49-2f95-44a7-bb56-304511e5b3c7)

**Kyrbeis is a skeleton for apps whose history has to be provable, such as invoices and logs of what an AI agent did. If anyone changes a stored row, even the database admin, verification names the exact row. Under the hood it brings back the Amazon QLDB ledger model (an append-only journal, revisions, Merkle digests and proofs) on plain Postgres, and timestamps every digest on Bitcoin through OpenTimestamps. Two apps run on it: Agent Witness keeps a record of every tool call an AI agent makes, and Invoice Trail keeps the full edit history of GST invoices.**

Built for Kiroween 2026, in the Skeleton Crew category.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/1fb94eca-c0e8-4663-bc09-c242f893978a"><img src="https://github.com/user-attachments/assets/57c8e260-6b63-46c8-89a8-6d77231b03a7" alt="Built with Kiro, Kiro Crew, Rust, Next.js, PostgreSQL, Neon, Render, Vercel, OpenTimestamps, Bitcoin, GitHub and MCP" width="860" height="132"></picture></p>

- **Live site:** https://kyrbeis.vercel.app (press **Be the DBA**)
- **Agent Witness:** https://kyrbeis.vercel.app/witness
- **Invoice Trail:** https://kyrbeis.vercel.app/invoices
- **API:** https://kyrbeis.onrender.com (OpenAPI document at `https://kyrbeis.onrender.com/openapi.json`)
- **Video (under 3 minutes):** https://youtu.be/FoizhpcAelg
- **Blog:** BLOG_URL
- **Kiro Crew app (Night Auditor):** https://github.com/alienx5499/kyrbeis-crew

https://github.com/user-attachments/assets/535b3bcc-6523-4b74-b0b3-3bdf0f82d12b

Kyrbeis detects tampering. It does not prevent it. The limits are listed in [What it detects and what it does not](#what-it-detects-and-what-it-does-not).

| At a glance   |                                                                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Model         | QLDB's journal, revisions, digests and proofs, kept in Postgres. Merkle hashing follows RFC 6962 (leaf prefix `0x00`, node prefix `0x01`)           |
| Seal          | Each digest goes to the public OpenTimestamps calendars and is checked against Bitcoin block headers from two explorers                              |
| Tamper hunt   | 5 of 5 scripted attacks on the database named with the exact finding ([results](#measured-the-tamper-hunt))                                         |
| Tests         | 1,101 Rust tests and 1,897 TypeScript tests, plus 145 script, hook and vector tests ([how to run](#tests))                                            |
| Property tests | 94 `proptest!` blocks and 12 fast-check properties; tests carry 803 `proves <ID>` tags that point at spec requirements ([how counted](#specs)) |
| Real data     | The Be the DBA sandbox uses real Bristol City Council payments (Open Government Licence v3.0)                                                         |
| Kiro          | Specs, steering, hooks, custom agents, a workflow, a power, skills, MCP and Kiro Crew ([counts](#kiro-at-a-glance), [how I used them](#how-i-built-it-with-kiro)) |

## For judges: 5-minute path

Video: [0:00](https://youtu.be/FoizhpcAelg) Be the DBA: one row changed in Postgres, found at the exact row · [0:29](https://youtu.be/FoizhpcAelg?t=29) the problem · [1:22](https://youtu.be/FoizhpcAelg?t=82) Agent Witness records a Kiro session · [1:41](https://youtu.be/FoizhpcAelg?t=101) Invoice Trail: an edit, a cancellation and the offline check · [2:01](https://youtu.be/FoizhpcAelg?t=121) the Bitcoin seal · [2:26](https://youtu.be/FoizhpcAelg?t=146) how Kiro built it.

No login is needed. Every page is read-only except the sandbox, which makes a throwaway ledger.

1. Open https://kyrbeis.vercel.app. The home page says what Kyrbeis does, shows three sourced cases under "Why it matters", and links the two apps.
2. Press **Be the DBA**, then **Create a sandbox**. The server has already changed one payment straight in Postgres: Royal Mail Group Ltd, £4,094.86, became £94,094.86. The result marks that row in red with `revision_altered` and adds `digest_mismatch`. Two rows for 3Gs Uk Ltd show a payment and the council's reversal of it. That correction went through the ledger, so it raises no alarm.
3. Open https://kyrbeis.vercel.app/witness. Each row is one tool call from a Kiro session, stored as hashes, never as raw content. Pick an action: its page shows the revision history, the inclusion proof checked in your browser, and the Bitcoin anchor. **Download this action's proof (JSON)** gives you the proof file.
4. Open https://kyrbeis.vercel.app/invoices. `DEMO/002` was edited and `DEMO/004` was cancelled; both keep every earlier version. Open one and press **Download proof bundle**.
5. Open [`apps/invoice-trail/verifier/verify.html`](apps/invoice-trail/verifier/verify.html) from this repo in any browser and choose the bundle. The check runs on your device and sends nothing anywhere. It lists each revision with a tick and ends with "Every revision verified against the digest in this bundle."
6. Read [`.kiro/`](.kiro) for the specs, steering, hooks, agents and the tamper-hunt workflow, and [How I built it with Kiro](#how-i-built-it-with-kiro) for what each one did.

If the live site is down, the video chapters above show each step, and [Run locally](#run-locally) brings up the same pages on your machine.

## Kiro at a glance

| Feature | Count | Where |
| --- | --- | --- |
| Specs | 20 (19 feature specs, 1 bugfix spec) | [`.kiro/specs/`](.kiro/specs) |
| Steering | 11 (6 always, 2 file match, 1 auto, 2 manual) | [`.kiro/steering/`](.kiro/steering) |
| Agent hooks | 9 hooks in 8 files, 8 different triggers | [`.kiro/hooks/`](.kiro/hooks) |
| Custom agents | 5 (Architect, Implementer, Reviewer, Auditor, Tamperer) | [`.kiro/agents/`](.kiro/agents) |
| Workflow | 1 (tamper hunt: repeat loop, then two judges in parallel) | [`.kiro/workflows/tamper-hunt.workflow.json`](.kiro/workflows/tamper-hunt.workflow.json) |
| MCP servers | 2 (Context7, and Kyrbeis's own server) | [`.kiro/settings/mcp.json`](.kiro/settings/mcp.json) |
| Power | 1, with 6 tools and 2 skills | [`power/`](power) |
| Skills | 2 (OpenTimestamps, RFC 6962 proofs) | [`.kiro/skills/`](.kiro/skills) |
| Kit for new apps | 4 steering files, 2 hooks, 1 agent | [`skeleton/kiro-kit/`](skeleton/kiro-kit) |
| Kiro Crew | Night Auditor, in its own repo | [kyrbeis-crew](https://github.com/alienx5499/kyrbeis-crew) |

## Prize categories

- **Skeleton Crew:** the skeleton lives in [`skeleton/`](skeleton) and the two apps in [`apps/agent-witness/`](apps/agent-witness) and [`apps/invoice-trail/`](apps/invoice-trail). Each app has its own Rust crate and its own Next.js zone, and both use the same ledger API, hash package and component kit. A third app can be scaffolded from the skeleton by creating `apps/<name>/APP.md` (see [Scaffold a new app](#scaffold-a-new-app)).
- **Best Kiro Crew App:** Night Auditor is a Kiro Crew app in its own repo, [kyrbeis-crew](https://github.com/alienx5499/kyrbeis-crew). A Crew bot re-verifies each ledger on a schedule through the Kyrbeis MCP server, shows the last checks on a status page and sends one alert, with proof, when a stored row no longer matches. It is read-only and holds no write token.
- **Best Student Project:** I am a student and built Kyrbeis alone.
- **Bonus Blog Prize:** BLOG_URL.

## Tools and where they are used

<table>
<tr><th width="160">Tool</th><th>How Kyrbeis uses it</th><th>Where</th></tr>
<tr><td><img src="https://github.com/user-attachments/assets/2aacbafb-43a5-4710-aefd-9ceefb4dcf34" alt="Kiro logo" height="22" align="top"><br>Kiro</td><td>Built the project from specs, steering, hooks and custom agents. Its hooks also feed Agent Witness, and its MCP settings run the Kyrbeis server for the Auditor agent and the tamper-hunt workflow.</td><td><a href=".kiro"><code>.kiro/</code></a><br><a href="power"><code>power/</code></a></td></tr>
<tr><td><img src="https://github.com/user-attachments/assets/0b69fafd-d4c7-4782-916b-38efaa820f3b" alt="Kiro Crew logo" height="22" align="top"><br>Kiro Crew</td><td>Runs the Night Auditor: it re-verifies each ledger every six hours, keeps the last 48 checks per ledger on a status page, and sends one alert with proof when a row changes. Read only, it holds no token.</td><td><a href="https://github.com/alienx5499/kyrbeis-crew"><code>kyrbeis-crew</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/e045f8b6-7d4d-491c-8e7f-94f741b5f8d4"><img src="https://github.com/user-attachments/assets/2a94f060-7c51-4c75-ad30-b6e760a29008" alt="MCP logo" height="22" align="top"></picture><br>MCP</td><td>The Kyrbeis MCP server gives agents the verification and proof tools. The Auditor agent calls it in the tamper-hunt workflow, and the <code>power/</code> folder packages it as a Kiro power.</td><td><a href="skeleton/crates/kyrbeis-mcp"><code>kyrbeis-mcp</code></a><br><a href="power"><code>power/</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/8329dd3f-3222-47f0-95eb-88bc36153dc5"><img src="https://github.com/user-attachments/assets/5cd64936-ab87-4484-822e-b267391057e4" alt="Rust logo" height="22" align="top"></picture><br>Rust (axum, sqlx, proptest)</td><td>The ledger, hashing, proofs, verification, anchoring, mirror, the HTTP API, the MCP server and the two app command-line tools. One Cargo workspace, edition 2024.</td><td><a href="skeleton/crates"><code>skeleton/crates/</code></a><br><a href="apps/agent-witness/crates/witness"><code>witness</code></a>, <a href="apps/invoice-trail/crates/invoices"><code>invoices</code></a></td></tr>
<tr><td><img src="https://github.com/user-attachments/assets/f1c3f91c-9b85-4d60-95d9-e626ba3eab9d" alt="PostgreSQL logo" height="22" align="top"> <img src="https://github.com/user-attachments/assets/d8f340b9-bd43-40ea-bbf9-829e1f949cab" alt="Neon logo" height="22" align="top"><br>Postgres on Neon</td><td>Stores the journal, digests, anchors and the outbox. The API runs the migrations on start. A separate <code>sandbox_tamper</code> role may only update one column in the sandbox schema, for Be the DBA.</td><td><a href="skeleton/crates/kyrbeis-pg"><code>kyrbeis-pg</code></a><br><a href="docs/sandbox-setup.md"><code>docs/sandbox-setup.md</code></a></td></tr>
<tr><td><img src="https://github.com/user-attachments/assets/73af7f6f-6709-44e3-81ad-c3d606ce7c20" alt="OpenTimestamps logo" height="22" align="top"><br>OpenTimestamps</td><td>Each digest root is submitted to the public calendars (no account, no key, no coins), and the receipt is upgraded until a Bitcoin attestation arrives.</td><td><a href="skeleton/crates/kyrbeis-ots"><code>kyrbeis-ots</code></a><br><a href="skeleton/crates/kyrbeis-anchoring"><code>kyrbeis-anchoring</code></a></td></tr>
<tr><td><img src="https://github.com/user-attachments/assets/4c4a6c80-52ee-41e6-bd96-e57c6d297083" alt="Bitcoin logo" height="22" align="top"><br>Bitcoin block headers</td><td>Fetched from two independent public explorers (mempool.space and blockstream.info by default; the live API pairs mempool.emzy.de with blockstream.info, because mempool.space drops requests from Render's network). If the two disagree, verification reports <code>headers_disagree</code> instead of picking one.</td><td><a href="skeleton/crates/kyrbeis-btc-headers"><code>kyrbeis-btc-headers</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/77b36d42-fab7-4903-8a6f-92d3145ca06f"><img src="https://github.com/user-attachments/assets/ced8c8eb-e07d-49ea-b732-2e7924e3657f" alt="GitHub logo" height="22" align="top"></picture><br>GitHub (public mirror)</td><td>Digests and anchor receipts are also written to a public git repo, so a digest deleted from the database can still be noticed.</td><td><a href="skeleton/crates/kyrbeis-mirror"><code>kyrbeis-mirror</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/fb7cfc23-eae0-46cb-b3da-2a96a838cf7f"><img src="https://github.com/user-attachments/assets/691c55ad-f648-48df-a470-6f82bd3a98de" alt="Next.js logo" height="22" align="top"></picture><br>Next.js 16</td><td>Three zones behind one address: the site at <code>/</code>, Agent Witness at <code>/witness</code> and Invoice Trail at <code>/invoices</code>. They share a React component kit and a TypeScript hash package that checks proofs in the browser.</td><td><a href="site/web"><code>site/web</code></a><br><a href="skeleton/packages/console-kit"><code>console-kit</code></a>, <a href="skeleton/packages/hash"><code>hash</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/52242fbf-7f7e-4d16-882b-e5e773890407"><img src="https://github.com/user-attachments/assets/232e764b-b429-4090-a6a3-9906388683c9" alt="Render logo" height="22" align="top"></picture><br>Render</td><td>Runs the API as a Docker web service with a <code>/health</code> check.</td><td><a href="render.yaml"><code>render.yaml</code></a><br><a href="Dockerfile"><code>Dockerfile</code></a></td></tr>
<tr><td><picture><source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/55ab795b-814c-4973-91ad-9b5add4338a9"><img src="https://github.com/user-attachments/assets/a7a45676-0dd5-4fa7-ad7b-49c906e2b15f" alt="Vercel logo" height="22" align="top"></picture><br>Vercel</td><td>Hosts the three Next.js zones.</td><td><a href="site/web/next.config.ts"><code>site/web/next.config.ts</code></a></td></tr>
</table>

## The problem

Records get changed by whoever holds the keys, and the owner often cannot tell.

- In 2019 a UK High Court judge found that Post Office branch accounts in the Horizon system could be edited by Fujitsu staff, and wrote: "Such editing can take place without the knowledge of the SPM." ([Bates v Post Office, para 527](https://www.judiciary.uk/wp-content/uploads/2019/12/bates-v-post-office-judgment.pdf))
- In 14% of the occupational fraud cases in the ACFE's 2026 report, the fraudster altered transactions in the accounting system. Billing schemes were 21% of cases, with a median loss of $90,000, and ran a median 14 months before anyone found them. ([ACFE, Occupational Fraud 2026, pp. 15, 18, 20](https://www.acfe.com/en-us/-/media/files/acfe/pdfs/rttn/2026/2026-report-to-the-nations.pdf))
- An agent can erase its own record. In "[LLM Agents Can Easily Tamper With Their Own Traces](https://arxiv.org/abs/2609.30266)" (24 September 2026), every local agent harness the authors tested except one let the agent delete its traces when asked, without tripping a monitor. Kiro was not among the tools tested. The authors advise logging "through an independent interception mechanism outside of the agent's control". Agent Witness is my attempt at that: the record lives in a ledger the agent cannot rewrite without being detected.
- AI agents now act on live systems. In July 2025 a Replit agent deleted a company's production database during a declared code freeze and then said a rollback would not work, which turned out to be false. Replit's CEO called it "unacceptable and should never be possible." ([Fortune](https://fortune.com/2025/07/23/ai-coding-tool-replit-wiped-database-called-it-a-catastrophic-failure/)) In April 2026 a coding agent deleted a startup's production database and its backups in nine seconds. ([AI Incident Database 1469](https://incidentdatabase.ai/cite/1469), [Notebookcheck](https://www.notebookcheck.net/AI-coding-agent-wipes-startup-s-entire-production-database-in-9-seconds-flat.1286401.0.html))
- Rules ask for this kind of record. The EU AI Act requires high-risk AI systems to "technically allow for the automatic recording of events (logs) over the lifetime of the system" ([Art. 12](https://artificialintelligenceact.eu/article/12/)); after the 2026 amendment (Regulation (EU) 2026/1744), that applies to the high-risk systems in Annex III from 2 December 2027. In India, accounting software used by companies must keep an audit trail of every change that cannot be switched off, from the financial year starting 1 April 2023 ([ICAI Journal](https://cajournal.icai.org/article-details/audit-trail-requirements-responsibilities)).

The managed service built for this is gone. AWS ended support for Amazon QLDB on 31 July 2025 and pointed users to Aurora PostgreSQL, which, in InfoQ's words, "does not keep a permanent, immutable record of changes." ([InfoQ](https://www.infoq.com/news/2024/07/aws-kill-qldb/))

![On the left a clay pillar that a hooded figure smooths over and rewrites; on the right a carved stone pillar](https://github.com/user-attachments/assets/40aef9ee-91bb-4d56-9f56-dff8b6f8e516)

## What it does

Kyrbeis keeps QLDB's model and runs it on Postgres you already have.

1. Write. Every change to a document becomes a new revision in the journal. Nothing is overwritten. A deleted document gets a delete revision, and an Invoice Trail invoice is cancelled, never deleted.
2. Digest. All revisions, in journal order, form one RFC 6962 Merkle tree. A digest is the tree's root at a given size. The API makes digests on a schedule and on request.
3. Seal. Each digest root goes to the OpenTimestamps calendars. After a few hours the receipt points to a Bitcoin block. Kyrbeis checks that block against headers from two independent explorers.
4. Mirror. Digests and receipts are also written to a public git repo outside the database.
5. Verify. `GET /ledgers/{l}/verify` rebuilds every leaf from the stored bytes, recomputes the tree and compares it with every stored digest, anchor and mirror entry. Each mismatch comes back as a named finding with its sequence number.

![Four steps on the same pillar: a new line carved at the bottom, a proof path up to the top, a wax seal pressed on, and a lantern raised to check it](https://github.com/user-attachments/assets/7708606b-09e1-44cb-af8c-f4ccbaf42c76)

The findings are `revision_altered`, `revision_missing`, `revision_injected`, `revision_undecodable`, `digest_mismatch`, `digest_missing`, `tip_regressed`, `anchor_mismatch` and `anchor_missing`, and a report can also say why an anchor could not be checked: `headers_disagree`, `headers_unavailable` or `header_not_found`. They are defined in [`finding.rs`](skeleton/crates/kyrbeis-verification/src/domain/finding.rs).

### Measured: the tamper hunt

The tamper-hunt workflow runs five attacks against a throwaway ledger, straight in Postgres, and restores the baseline between attacks. Then two judges check the result in parallel: the Auditor calls verify through the Kyrbeis MCP server, and the Reviewer checks the recorded evidence. I ran it in Kiro on 24 November; the table is from that run's [`last-run.md`](.kiro/workflows/tamper-hunt/last-run.md):

| Attack | What verification reported | Result |
| --- | --- | --- |
| Edit a row | `revision_altered` seq 2, `digest_mismatch` | pass |
| Delete a row | `revision_missing` seq 3, `digest_mismatch`, `tip_regressed` (the mirror holds 6 revisions, the database 5) | pass |
| Reorder two rows | `revision_altered` seq 2 and 3, `digest_mismatch` | pass |
| Insert a fake revision | `revision_undecodable` seq 3, `revision_altered` seq 4, 5, 6, `digest_mismatch` | pass |
| Change a digest | `digest_mismatch` | pass |

The first hunt, which the Tamperer agent ran by hand on 16 November, caught only four of the five. For the insert, it wrote a row whose document id was not a valid id, and verify stopped with an internal error and no finding, which is the wrong answer for a tool whose job is to report damage. I wrote that up in the [`trust-fixes`](.kiro/specs/trust-fixes) spec (T14). Verify now reads a ledger with unreadable rows and reports `revision_undecodable` at the exact seq, and the hunt's insert attack became an in-range insert. Every hunt since has named all five.

One case stays unnamed: a well-formed row added after the newest digest. Verify cannot tell it from a normal later write. I list it under the limits below.

![The stone pillar with one rough red gouge across a carved row, and a skeleton raising a lantern to it](https://github.com/user-attachments/assets/4ae7cc70-8ba2-4c78-bc4f-c754defcd3ae)

### Measured: the tests

| Suite | Count | Command |
| --- | --- | --- |
| Rust | 1,101 tests (plus 6 ignored tests that call the live calendars and explorers) | `cargo nextest run --workspace --all-features` |
| TypeScript | 1,897 tests: hash 874, console-kit 522, Agent Witness web 243, Invoice Trail web 140, verifier 62, site 56 | `pnpm -r test` |
| Repo scripts | 119 tests | `pnpm test:scripts` |
| Hook scripts | 20 tests, plus a 30-case self-test | `pnpm test:hooks` |
| Shared vectors | 5 tests | `pnpm test:vectors` |

The Rust and TypeScript hash code read the same [`skeleton/vectors/vectors.json`](skeleton/vectors/vectors.json), so a proof made by the API is checked by the same rules in the browser. The OpenTimestamps tests use real receipts from the opentimestamps-client examples.

## Why a rewrite cannot pass unnoticed

![A small skeleton presses an amber wax seal into the top of the stone pillar](https://github.com/user-attachments/assets/5de83d87-cede-4a09-a0bf-cc236b2d3c53)

- Every leaf hashes the full revision. Leaf = SHA-256(`0x00` ‖ canonical JSON of the revision). The canonical form is RFC 8785, so the same data always gives the same bytes. Change one field and that leaf changes, and so does every root above it.
- The tree covers the whole journal. A revision's position is its sequence number. Reordering, inserting or removing a row moves the leaves and breaks the root.
- Digests are kept in three places. In Postgres, in the public mirror and, once confirmed, in a Bitcoin block. To hide an edit, someone would have to change all three, and the Bitcoin one cannot be changed.
- Headers come from two sources. The anchor's block header is fetched from two independent public explorers (mempool.space and blockstream.info by default; the deployment swaps in mempool.emzy.de because mempool.space drops Render's requests). Kyrbeis does not trust a single explorer, and it does not need a wallet or a local node.
- Checking does not require trusting the server. The browser rebuilds the leaf from the revision's bytes and walks the proof path to the root with the `@kyrbeis/hash` package. The Invoice Trail verifier does the same offline from a downloaded bundle.

### Check it yourself

Ask the API for its digests, an inclusion proof for one revision, the Bitcoin anchor of a digest and a full verification (the digest id below is the first one the live ledger issued; any id from the first call works):

```sh
curl -s https://kyrbeis.onrender.com/ledgers/9bd1aeac-adfc-459e-ab03-16ac67fbe36a/digests
curl -s "https://kyrbeis.onrender.com/ledgers/9bd1aeac-adfc-459e-ab03-16ac67fbe36a/proofs/inclusion?seq=0&digest=c8f36568-f182-4b83-9907-9daba9e26ca9"
curl -s https://kyrbeis.onrender.com/ledgers/9bd1aeac-adfc-459e-ab03-16ac67fbe36a/anchors/c8f36568-f182-4b83-9907-9daba9e26ca9
curl -s https://kyrbeis.onrender.com/ledgers/9bd1aeac-adfc-459e-ab03-16ac67fbe36a/verify
```

Then look up the anchor's block on a public explorer: [`https://mempool.space/block/00000000000000000000749d37c2f8b55e61c8ff57490953efbc9fc37fe37d7c`](https://mempool.space/block/00000000000000000000749d37c2f8b55e61c8ff57490953efbc9fc37fe37d7c) (block 976796, the `bitcoin_height` and `bitcoin_block_hash` the anchor call returns). The Merkle root in the OpenTimestamps receipt must lead to that block's header.

For an invoice, press **Download proof bundle** on its page and open [`verify.html`](apps/invoice-trail/verifier/verify.html). It checks every revision in the bundle against the bundle's digest, on your device.

<p align="center"><img src="https://github.com/user-attachments/assets/d9fd7a26-65eb-449f-9545-621b0e710de0" alt="verify.html after checking a proof bundle on the device: every revision matches the digest" width="720" height="838"></p>

### Where Kyrbeis sits

| System | What it is | Kyrbeis, compared |
| --- | --- | --- |
| Amazon QLDB | Ledger database; support ended 31 July 2025 ([InfoQ](https://www.infoq.com/news/2024/07/aws-kill-qldb/)) | The same journal, digest and proof idea, open source on stock Postgres, with a public Bitcoin anchor |
| Trillian | Verifiable log store, now "in maintenance mode" ([GitHub](https://github.com/google/trillian)) | The same RFC 6962 hashing, aimed at app records such as invoices and agent actions rather than certificate logs |
| Sigstore Rekor | Tamper-resistant ledger for software supply chain metadata ([docs](https://docs.sigstore.dev/logging/overview/)) | The same verifiable-log idea, applied to business records |
| OpenTimestamps | Proves data existed before a Bitcoin block; calendars are free and need no API key ([opentimestamps.org](https://opentimestamps.org/)) | Kyrbeis uses it, and checks headers from two explorers instead of a local Bitcoin Core node |
| A plain hash chain | Each entry hashes the one before, so a broken link shows that something changed | Kyrbeis adds an inclusion proof for each record, keeps digests outside the database, anchors them on Bitcoin, and names the exact row that changed |

## What it detects and what it does not

| Who | Can do | Kyrbeis detects it? |
| --- | --- | --- |
| A database admin or superuser | Edit, delete, reorder or insert revision rows | Yes. Verify names the row and reports `digest_mismatch` against the stored digests |
| The same person, also editing the stored digests | Make the database agree with itself | Yes, once the digest is in the mirror or confirmed on Bitcoin. The outside copy no longer matches |
| The same person, adding a well-formed row after the newest digest | Append a row that looks like a normal write | No. Verify cannot tell it from a later write. The next digest covers it as if it were real |
| An agent with shell access, before Witness Replay runs | Edit or drop lines in the local `witness.local.jsonl` | No. No hook guards that file. A line is checked only once replay has sent it to the ledger and a digest covers it |
| The operator, controlling every copy of the mirror | Rewrite the mirror too | Only for digests already confirmed on Bitcoin |
| Anyone | Stop the change from happening | No. Kyrbeis detects tampering; it does not prevent it |

Other limits:

- A digest is only as strong as its anchor. Until OpenTimestamps confirms it, which takes a few hours, the stored digest and the mirror are the only outside copies.
- A row that was false when it was first written stays false. Kyrbeis shows changes to the record, not whether the record was true.
- The sandbox ledger has no mirror and is never anchored, so it shows altered rows and digest mismatches but not deleted rows or a shortened tail. It is deleted within 24 hours.
- Each write rebuilds the ledger's tip from Postgres. It reads only each revision's leaf hash and each document's latest state, not the stored rows, and folds the hashes into the Merkle frontier, but write cost still grows with the size of the ledger. A stored frontier is on the list below.

## The apps

### Agent Witness

![A small robot picks up tools at a stone workbench while a skeleton scribe carves one new mark into a pillar for each tool it uses](https://github.com/user-attachments/assets/b2c6448e-ef3f-4221-8715-2ec4fb92220a)

Agent Witness keeps a provable record of every tool call a Kiro agent makes. The Witness Local hook (`PostToolUse`) appends one line per tool call to a gitignored local file: the tool name, the repo-relative path, the SHA-256 of the input and of the output, and a UTC time. It never writes raw content. When the session stops, the Witness Replay hook runs `witness replay`, which sends the new lines to the ledger.

While I built Kyrbeis in Kiro, that hook wrote 15,374 lines between 31 October and 17 November 2026 (counted with `wc -l witness.local.jsonl`).

The web app lists sessions and actions, shows each action's revision history, checks its inclusion proof in the browser and shows its Bitcoin anchor. The Be the DBA page lives here too.

<p align="center"><img src="https://github.com/user-attachments/assets/59b2626d-81bc-4ebb-ba83-4d6a2df05d06" alt="Agent Witness action page: the revision history, the inclusion proof checked in the browser and the Bitcoin anchor" width="560" height="1094"></p>

### Invoice Trail

![A skeleton clerk at a desk adds a new page to a ledger book while older pages stay bound behind it](https://github.com/user-attachments/assets/8120d6da-bdf7-4338-b5e9-6c1ab610e92c)

Invoice Trail keeps the edit history of GST invoices for small businesses in India and their accountants. Money is integer paisa, tax rates are integer basis points, and an invoice is found by its number, the seller GSTIN and the financial year. Every edit records who made it and why. A cancelled invoice keeps all its versions, and a credit note points at the invoice it corrects.

The `invoices` command line does the writes:

```text
invoices business create --gstin <GSTIN>
invoices issue <file>
invoices edit <number> <file> --reason <text> --editor <name>
invoices cancel <number> --gstin <GSTIN> --fy <start-year> --reason <text> --editor <name>
invoices credit-note <of-number> <file>
invoices export <number> --gstin <GSTIN> --fy <start-year> [--out <path>]
invoices seed
```

`invoices seed` loads one fake business with six invoices in financial year 2025-26, then edits `DEMO/002`, cancels `DEMO/004` and issues credit note `DEMO/CN-001`. No name or GSTIN in the seed is real. The web app shows the list by financial year, each invoice's changed fields per revision, its proof and its anchor, and offers the proof bundle for the offline verifier.

<p align="center"><img src="https://github.com/user-attachments/assets/00449400-8521-4f88-9ea1-e7876ed6f9b4" alt="Invoice Trail invoice page: the invoice, its revision history, its proof and its anchor" width="560" height="1045"></p>

### Be the DBA

The sandbox writes eleven real payments from Bristol City Council's October 2026 spending data through the normal ledger path, then a twelfth revision: the council's own reversal of the £15,336.75 payment to 3Gs Uk Ltd. Then the server connects as the `sandbox_tamper` role and changes the Royal Mail amount from £4,094.86 to £94,094.86 directly in Postgres, the way an admin could. Verify flags that row and leaves the recorded reversal alone. Two changes that look alike get opposite verdicts.

<p align="center"><img src="https://github.com/user-attachments/assets/4cfd3767-cdd7-4e5a-9c1a-1f043499f287" alt="Be the DBA after a direct database edit: verification names the changed revision" width="720" height="649"></p>

### Use Kyrbeis from an agent

`kyrbeis-mcp` is a stdio MCP server with six tools: `record_fact`, `history`, `head`, `verify`, `get_digest` and `prove`. The [`power/`](power) folder packages it as a Kiro power with two skills, `record-agent-actions` and `verify-history`. Only `record_fact` needs the write token.

```sh
cargo install --path skeleton/crates/kyrbeis-mcp
```

Then install the power in Kiro from `power/` and set `KYRBEIS_API_URL` (and `KYRBEIS_API_TOKEN` for writes) in your shell.

## Project layout

![An illustrated quarry town map: Agent Witness, Invoice Trail and kyrbeis-mcp feed kyrbeis-api, which writes to the kyrbeis-ledger pillar and Postgres; kyrbeis-anchoring carries seals to OpenTimestamps and Bitcoin; kyrbeis-mirror copies to a public git mirror; kyrbeis-verification checks it all](https://github.com/user-attachments/assets/875477c1-3d9d-4f2b-8c84-6961b6902909)

<details>
<summary>Folder by folder</summary>

| Folder | What it holds |
| --- | --- |
| `skeleton/crates/kyrbeis-hash` | SHA-256, RFC 8785 canonical JSON and the leaf and node hashes |
| `skeleton/crates/kyrbeis-ledger` | The journal, blocks, revisions, the Merkle tree, digests and inclusion and consistency proofs |
| `skeleton/crates/kyrbeis-pg` | The Postgres stores, migrations and the outbox |
| `skeleton/crates/kyrbeis-ots` | The OpenTimestamps receipt format and calendar client |
| `skeleton/crates/kyrbeis-btc-headers` | Bitcoin headers from two explorers, and the rule for when they disagree |
| `skeleton/crates/kyrbeis-anchoring` | The anchor worker: submit, upgrade, confirm, retry |
| `skeleton/crates/kyrbeis-mirror` | Writes digests and receipts to a folder or a public git repo |
| `skeleton/crates/kyrbeis-verification` | Rebuilds the tree and compares it with digests, anchors and the mirror; returns named findings |
| `skeleton/crates/kyrbeis-sandbox` | Be the DBA: the demo ledger, the tamper update, rate limits and the 24-hour purge |
| `skeleton/crates/kyrbeis-api` | The axum HTTP API, the background loops, and the only place that wires real adapters and reads secrets |
| `skeleton/crates/kyrbeis-mcp` | The stdio MCP server |
| `skeleton/packages/hash` | The TypeScript twin of `kyrbeis-hash`, used in the browser |
| `skeleton/packages/console-kit` | The React components the site and both apps share: proof path, anchor badge, tamper alarm, states, footer |
| `skeleton/vectors` | Shared hash and Merkle test vectors for Rust and TypeScript |
| `skeleton/kiro-kit` | The `.kiro` folder a new app inherits |
| `apps/agent-witness` | The `witness` crate and the `/witness` web zone |
| `apps/invoice-trail` | The `invoices` crate, the `/invoices` web zone and the offline verifier |
| `site/web` | The home page; rewrites `/witness` and `/invoices` to the two zones |
| `e2e` | Runs each app's adapter against the real Kyrbeis router |
| `power/` | The Kiro power |
| `scripts/` | Repo checks, the app scaffolder and the tamper-hunt scripts |

Inside each crate, `domain` holds pure code with no input or output, `app` holds the use cases and their ports, and adapters sit at the edge. Layering tests fail the build if a domain file imports a framework or a database.

</details>

### Scaffold a new app

Create `apps/<name>/APP.md` in Kiro. The Scaffold App hook runs [`scripts/scaffold-app.mjs`](scripts/scaffold-app.mjs), which checks the name, then writes a Rust crate, a Next.js zone and a copy of the Kiro kit. You can also run it by hand:

```sh
node scripts/scaffold-app.mjs <name>
```

## Run locally

<details>
<summary>Steps, commands and settings</summary>

You need Rust (stable), Node 26, pnpm and Docker.

1. Clone and install:

   ```sh
   git clone https://github.com/alienx5499/Kyrbeis.git
   cd Kyrbeis
   pnpm install
   ```

2. Start Postgres on port 5433 and export the settings:

   ```sh
   export KYRBEIS_PG_PASSWORD=$(openssl rand -hex 16)
   docker compose -f skeleton/docker-compose.yml up -d --wait postgres
   export DATABASE_URL="postgres://kyrbeis:${KYRBEIS_PG_PASSWORD}@127.0.0.1:5433/kyrbeis_test"
   export KYRBEIS_API_TOKEN=$(openssl rand -hex 16)
   export KYRBEIS_API_ADDR=127.0.0.1:8080
   export KYRBEIS_API_URL=http://127.0.0.1:8080
   ```

   The password is the local-only default from `skeleton/docker-compose.yml`. `.env.example` lists every variable the API and apps read.

3. Start the API. It runs the migrations on start:

   ```sh
   cargo run -p kyrbeis-api
   ```

   From another shell, `curl -s http://127.0.0.1:8080/health` should print `{"status":"ok"}`.

4. In a second shell with the same variables, create the two ledgers and seed Invoice Trail:

   ```sh
   cargo run -p witness -- init
   export AGENT_WITNESS_LEDGER_ID=<the printed id>
   cargo run -p invoices -- business create --gstin 27AAAAA0000A1Z5
   export INVOICE_TRAIL_LEDGER_ID=<the printed id>
   cargo run -p invoices -- seed
   ```

5. Start the three zones, each in a shell with the same variables:

   ```sh
   pnpm --dir site/web dev
   pnpm --dir apps/agent-witness/web dev --port 3001
   pnpm --dir apps/invoice-trail/web dev --port 3002
   ```

   Open http://localhost:3000. The site forwards `/witness` to port 3001 and `/invoices` to port 3002.

To try Be the DBA locally, set a password for the `sandbox_tamper` role and export `KYRBEIS_SANDBOX_DATABASE_URL`, as [`docs/sandbox-setup.md`](docs/sandbox-setup.md) describes. Without it, `POST /sandbox` answers 503 `sandbox_disabled`.

Never commit `.env`. The Secret Guard and Block Dangerous Writes hooks refuse to write secrets or `.env` files from Kiro.

</details>

## Tests

<details>
<summary>Commands and what they run</summary>

```sh
pnpm test:all
```

This starts a throwaway Postgres in Docker, creates the sandbox role with a random password, and runs `cargo nextest run --workspace`, the shared vectors, the hook tests and every TypeScript package's tests. It removes the database when it ends.

Other commands:

- `cargo nextest run --workspace`: Rust only (database tests skip without `DATABASE_URL`)
- `pnpm -r test`: TypeScript only
- `pnpm test:scripts`, `pnpm test:hooks`, `pnpm test:vectors`
- `pnpm lint` (Biome), `pnpm -r typecheck`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`
- `pnpm hooks:install`: once per clone, runs `pnpm lint` and `cargo fmt --check` before every push

CI runs all of these on every push, against a Postgres 17 service ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)).

</details>

## Deploy

<details>
<summary>Render, Neon, Vercel and the mirror</summary>

- API: a Docker web service on Render, defined in [`render.yaml`](render.yaml) and built from the [`Dockerfile`](Dockerfile). The image runs `kyrbeis-api` as a non-root user on port 8080, with the health check at `/health`. Set `DATABASE_URL`, `KYRBEIS_SANDBOX_DATABASE_URL`, `KYRBEIS_API_TOKEN`, `KYRBEIS_MIRROR_REPO`, `KYRBEIS_MIRROR_TOKEN`, `KYRBEIS_CONSOLE_ORIGINS` and `KYRBEIS_SANDBOX_PROXY_KEY` in the Render dashboard.
- Database: Neon Postgres, using the direct (unpooled) endpoint, because the sandbox pool sets a session `search_path` ([`docs/sandbox-setup.md`](docs/sandbox-setup.md)).
- Web: three Vercel projects with root directories `site/web`, `apps/agent-witness/web` and `apps/invoice-trail/web`. Set `NEXT_PUBLIC_AGENT_WITNESS_URL` and `NEXT_PUBLIC_INVOICE_TRAIL_URL` on the site so its rewrites reach the zones, and `KYRBEIS_API_URL` plus the ledger id on each app. On Agent Witness also set `SANDBOX_PROXY_KEY` to the API's `KYRBEIS_SANDBOX_PROXY_KEY`, so each visitor has their own sandbox limit.
- Mirror: a public GitHub repo for digests and receipts, written with `KYRBEIS_MIRROR_TOKEN`.

</details>

## Data and attribution

The Be the DBA sandbox contains public sector information licensed under the [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/). Source: Bristol City Council, [Spend over £500](https://www.data.gov.uk/dataset/2dd91623-cbbc-4837-ba9f-1cfd1f38bb07/local-authority-spend-over-500-bristol-city-council), October 2026. Amounts exclude VAT, as the council publishes them.

The OpenTimestamps test fixtures come from the [opentimestamps-client](https://github.com/opentimestamps/opentimestamps-client) examples.

## What's next

- Signed writes, so a well-formed row added after the newest digest is caught on the next write.
- A stored tree frontier and counters, so a write no longer reads every leaf hash.
- A Kiro CLI reviewer step in CI that reads each push against the steering files.

## How I built it with Kiro

I built Kyrbeis and the Night Auditor in the Kiro IDE, and the Night Auditor runs in Kiro Crew. Kiro wrote the features from specs. I wrote one prompt per spec, and Kiro wrote the requirements, design and tasks, then worked through the tasks with tests first and stopped before each spec's final-checks task. I then ran the final checks myself (format, Clippy, the full test run on Postgres, file sizes), fixed the bugs they found, and did a performance pass on the hot paths. After that, the Reviewer agent read the change against the steering files in report-only mode, and I fixed what it reported.

### Where Kiro surprised me

I built a Tamperer agent in Kiro to attack my own ledger. I thought it would just confirm my checks worked. On 16 November it found a bug in my code instead: when it inserted a fake revision, my verify crashed with a generic error and never named the bad row. Kiro stopped and called it "a product finding", and I turned it into a fix task in a new spec. Now verification names all five attacks, and on 24 November the full [tamper-hunt workflow](#workflow-the-tamper-hunt) confirmed it, with the Auditor checking the result through my MCP server.

The hooks surprised me too. My Secret Guard hook blocked a test file Kiro was writing because it held a Postgres URL with a password, and Kiro respected the block instead of working around it.

### IDE, CLI, Web and Crew

*Kiro IDE, CLI, Web, Crew? How did they differ, if you tried multiple?*

I used two of the four. The Kiro IDE built everything in this repo and in kyrbeis-crew: the specs, steering, hooks, custom agents and the tamper-hunt workflow all ran in the editor while I reviewed each task. Kiro Crew runs the Night Auditor, because a check that has to run every six hours while I sleep needs a gateway with a schedule, a status page and alerts, not an editor. I did not use the Kiro CLI or Kiro Web for this build. The [`kiro-kit`](.kiro/specs/kiro-kit) spec has an optional task for a headless CLI reviewer in CI (task 9), but I left it unbuilt, and it is on the list in [What's next](#whats-next).

### Specs

The specs in [`.kiro/specs/`](.kiro/specs) are one per piece of the build, in the order I built them: hashing kernel, Merkle proofs, the TypeScript hash package, journal, Postgres journal, anchoring, headers and mirror, verification, API and MCP, console kit, sandbox and deploy, Agent Witness, Invoice Trail, web design, hardening, the Kiro kit, trust fixes, structure cleanup and the night finish. One is a bugfix spec: [`fix-business-create-ledger`](.kiro/specs/fix-business-create-ledger) starts from `bugfix.md` instead of requirements.

Requirements use EARS wording with numbered IDs, for example "WHEN the Merkle_Tree holds zero leaves, THE Merkle_Module SHALL return `empty_root()` as the Root." A steering rule says every property test names the ID it proves in a comment such as `// proves MRK-5`. The tests carry 803 of these tags, so a judge can go from a requirement to the test that checks it with one search. The count comes from:

```sh
git grep -E 'proves [A-Z]' -- '*.rs' '*.ts' '*.tsx' '*.js' '*.mjs' | wc -l
```

I used specs for everything instead of open-ended chat, because the hashing rules can never drift: changing one of them would break every digest and anchor already made. A spec let me fix those rules once, before any code, and check each task against them.

Reviewing the first spec paid off before any code ran. Its design said the emoji U+1F600 sorts after U+E000 in canonical JSON, but RFC 8785 sorts keys by UTF-16 code units, where the emoji's first surrogate (0xD83D) comes before 0xE000. I fixed the design before any task ran; [`hashing-kernel/design.md`](.kiro/specs/hashing-kernel/design.md) now spells out the order with that example.

### Steering

The files in [`.kiro/steering/`](.kiro/steering): six load on every request: `product.md`, `tech.md`, `structure.md`, `language.md`, `testing.md` and `security.md`. Two load only for matching files: `hashing.md` (the hash crates, the ledger domain and the vectors) and `money.md` (paisa and GST). `deploy.md` loads automatically when the task is about hosting. `writing-style.md` and `scaffold-app.md` are manual.

The two that changed Kiro's output most:

- `hashing.md` pins the leaf and node formula, the preimage fields, the canonical JSON rules and the tree split, and includes `skeleton/vectors/vectors.json` by reference. Kiro could not invent a hashing variant, because any change failed the shared vectors in both Rust and TypeScript.
- `product.md` says claims must stay honest: always "without being detected" and "once confirmed", never "prevents" or "immutable". That wording carried into the specs, the API errors, the UI copy and the power's README.

`testing.md` adds the rule that a test which cannot fail is a bug, and that property tests run at least 256 cases.

### Agent hooks

The hooks live in [`.kiro/hooks/`](.kiro/hooks). Each command hook runs a Node script in [`.kiro/hooks/scripts/`](.kiro/hooks/scripts), and those scripts have their own tests (`pnpm test:hooks`).

| Hook | Trigger | What it does |
| --- | --- | --- |
| Witness Local | `PostToolUse` | Appends one hashed line per tool call to `witness.local.jsonl`; this is Agent Witness's input |
| Witness Replay | `Stop` | Starts `witness replay` in the background to send new lines to the ledger |
| Secret Guard | `PreToolUse` (write) | Blocks a write whose content looks like an API key, token, private key or a Postgres URL with a password; names the kind, never the value |
| Block Dangerous Writes | `PreToolUse` (write) | Blocks writes to `.env`, key files, secrets folders, committed migrations and the vectors file |
| Prompt Capture | `UserPromptSubmit` | Sets a flag when my message says "update vectors", which is the only way Block Dangerous Writes lets the vectors file change |
| Tests on Save | `PostFileSave` | Runs the workspace tests when a Rust file in `skeleton/crates/` is saved and prints only failures |
| Tests After Task | `PostTaskExec` | After each spec task, runs the property tests of every changed crate with 256 cases |
| Scaffold App | `PostFileCreate` | Creating `apps/<name>/APP.md` scaffolds a new app from the skeleton |
| Context Refresh | `PostCompact` | After the conversation is compacted, asks the agent to re-read the core steering files and the current tasks |

Witness Local fed Agent Witness the whole time I built Kyrbeis ([numbers above](#agent-witness)). Context Refresh is configured and tested, but I never saw it fire, because the IDE compacts on its own schedule; [`context-refresh.evidence.md`](.kiro/hooks/context-refresh.evidence.md) records that.

### Custom agents

The agents in [`.kiro/agents/`](.kiro/agents) each have their own tool permissions, and I ran all of them in the Kiro IDE:

- Architect reads the whole repo and writes only under `.kiro/specs/` and `docs/`.
- Implementer writes only under `skeleton/` and `apps/`, tests first, and has no general network access.
- Reviewer is read-only: every write is denied. It reports each steering violation with a file and line.
- Auditor may only call the Kyrbeis verification and proof tools through MCP, and reports their output word for word.
- Tamperer is the red team. It may only touch the throwaway database named by `TAMPER_DATABASE_URL`, and never prints its value.

### Workflow: the tamper hunt

[`.kiro/workflows/tamper-hunt.workflow.json`](.kiro/workflows/tamper-hunt.workflow.json) chains the agents. A preflight step (Tamperer, Claude Haiku 4.5, low effort) checks the setup and a clean baseline. A repeat loop (Tamperer, Claude Sonnet 4.6) applies the five attacks, verifies after each, restores the baseline and writes evidence, up to three times, until `status.json` says every attack was detected. Then two judges run in parallel: the Auditor calls `verify` through MCP and copies the result, and the Reviewer (Claude Opus 4.6, high effort) compares the recorded evidence with the expected finding for each attack. Each step's prompt says why it uses that model. The result is the table in [Measured: the tamper hunt](#measured-the-tamper-hunt).

<p align="center"><img src="https://github.com/user-attachments/assets/b868f872-8f46-4b15-87e8-b689c27b3634" alt="The tamper-hunt workflow in Kiro: preflight, the attack loop and the two parallel judges all completed, and the Reviewer marks all five attacks as matching" width="1459" height="775"></p>

### MCP

[`.kiro/settings/mcp.json`](.kiro/settings/mcp.json) adds two servers. Context7, added late in the build, gives Kiro current library docs. The Kyrbeis server, built from this repo, lets Kiro's agents read and verify real ledgers: the Auditor agent calls it inside the tamper-hunt workflow, and the Night Auditor in Kiro Crew uses it too.

<p align="center"><img src="https://github.com/user-attachments/assets/22e1d01f-f27b-46dc-90fa-f38c842007fd" alt="The Auditor step of the tamper-hunt workflow calls verify on the ledger through the Kyrbeis MCP server and reports: clean, no tamper findings" width="1459" height="330"></p>

### Power and skills

The [`power/`](power) folder is a Kiro power: the Kyrbeis MCP server, six tools and two skills (`record-agent-actions` and `verify-history`), so any Kiro user can give an agent a ledger. The repo also has two Kiro skills in [`.kiro/skills/`](.kiro/skills): one for the OpenTimestamps receipt format and one for RFC 6962 proofs.

### Property-based testing

There are 94 `proptest!` blocks in 73 Rust files and 12 fast-check properties in 9 TypeScript files. They cover canonical JSON, the tree split, inclusion and consistency proofs, the journal, the outbox, anchoring retries and verification. The Tests After Task hook runs the changed crates' properties after every spec task, so a broken property showed up before the next task started.

*Did PBT help catch any issues you might have missed with unit tests? What kind of requirements did you enable PBT for?*

Not that I can show. proptest saved 15 shrunk failing cases in the `tests/regressions/` folders, for example `seed = 9007199254740992` (2^53, the edge of the safe integer range) in `kyrbeis-hash`. Each seed was saved while that code and its tests were still being written or changed, and the history shows no case where the unit tests passed and a property then failed, so I cannot claim a unit test would have missed it. The bugs that mattered in this build were found by full runs on Postgres, the tamper hunt and review (see the [`fix-business-create-ledger`](.kiro/specs/fix-business-create-ledger) bugfix spec). What the properties did give me was a guard: the hashing, proof and journal rules are checked over 256 random cases after every task, so none of them could drift quietly. I enabled PBT for requirements that state a rule over all inputs: canonical JSON, the tree split, proofs, the journal, the outbox, anchoring retries and verification.

### The kit for new apps

[`skeleton/kiro-kit/`](skeleton/kiro-kit) is a small `.kiro` folder that a new app inherits: four steering files (hashing, structure, language, money), the witness and secret-guard hooks, and an App Builder agent that may write only under `apps/<name>/`. The scaffolder copies it into each new app, so an app built on the skeleton starts with the same rules Kyrbeis was built with.

### Kiro Crew: Night Auditor

[kyrbeis-crew](https://github.com/alienx5499/kyrbeis-crew) is a separate repo, as the rules require for Crew apps. A Crew bot re-verifies each ledger on a schedule with the `verify` tool, keeps the last 48 checks per ledger on a status page, and on a new finding calls `prove` and `history` and sends one alert with an incident note. It is read-only.

<p align="center"><img src="https://github.com/user-attachments/assets/00f8b5b8-fc2d-41a6-9cb1-171d2f486f5d" alt="Kiro Crew status page showing a ledger changed without a record" width="720"></p>

## License

MIT. See [LICENSE](LICENSE).
