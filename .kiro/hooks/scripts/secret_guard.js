#!/usr/bin/env node
// PreToolUse hook — Secret Guard
//
// Scans every string value anywhere in tool_input (including nested objects
// and arrays) for real-secret patterns. Blocks (exit 2) and names the kind
// found; never repeats the secret value.
//
// Each pattern is anchored with a word-boundary: the character immediately
// before the pattern must not be a letter, digit, underscore, or dash.
// This prevents false positives like "task-list-for-kv-hashing-kernel-spec"
// triggering the sk- pattern.
//
// Placeholders like ${DATABASE_URL} or $DATABASE_URL are stripped (replaced
// with empty string) before scanning, so postgres://u:${PASS}@host is safe.

// $VAR or ${VAR} — removed before scanning.
const PLACEHOLDER_RE = /\$\{?[A-Za-z_][A-Za-z0-9_]*\}?/g;

// Negative lookbehind: the character before the pattern is not [A-Za-z0-9_-].
// JS supports lookbehind in V8 (Node ≥ 10).
const NOT_WORD_CHAR = "(?<![A-Za-z0-9_\\-])";

const SECRET_PATTERNS = [
  // Anthropic first so sk-ant- does not also match the OpenAI pattern.
  {
    label: "Anthropic API key",
    re: new RegExp(`${NOT_WORD_CHAR}sk-ant-[A-Za-z0-9\\-_]{20,}`),
  },
  // OpenAI: sk- then optional prefix segments (like proj-), then key body.
  // Allows dashes and underscores throughout.
  {
    label: "OpenAI API key",
    re: new RegExp(`${NOT_WORD_CHAR}sk-(?!ant-)(?:[A-Za-z0-9\\-_]+-)?[A-Za-z0-9\\-_]{20,}`),
  },
  {
    label: "GitHub token (classic ghp_)",
    re: new RegExp(`${NOT_WORD_CHAR}ghp_[A-Za-z0-9]{36,}`),
  },
  {
    label: "GitHub fine-grained token",
    re: new RegExp(`${NOT_WORD_CHAR}github_pat_[A-Za-z0-9_]{20,}`),
  },
  {
    label: "AWS access key ID",
    re: new RegExp(`${NOT_WORD_CHAR}AKIA[0-9A-Z]{16}`),
  },
  {
    label: "PEM private key block",
    // -----BEGIN is always at the start of a line; lookbehind not needed.
    re: /-----BEGIN (?:RSA |EC |OPENSSH |DSA |)PRIVATE KEY/,
  },
  // Postgres URL with a real password: requires ≥4 non-@ chars before @.
  // After placeholder stripping, ${PASS} becomes "" giving 0 chars → no match.
  {
    label: "Postgres connection URL with password",
    re: /postgre(?:s|sql):\/\/[^:@\s]+:[^@\s]{4,}@/,
  },
];

// Recursively collect every string value from an arbitrary JSON value.
function collectStrings(val, out) {
  if (typeof val === "string") {
    out.push(val);
  } else if (Array.isArray(val)) {
    for (const item of val) collectStrings(item, out);
  } else if (val !== null && typeof val === "object") {
    for (const v of Object.values(val)) collectStrings(v, out);
  }
}

function scan(strings) {
  for (const s of strings) {
    const scrubbed = s.replace(PLACEHOLDER_RE, "");
    for (const { label, re } of SECRET_PATTERNS) {
      if (re.test(scrubbed)) return label;
    }
  }
  return null;
}

// Required as a module (for the shared pattern list): export it and do not read stdin.
if (require.main !== module) {
  module.exports = { SECRET_PATTERNS };
} else {
  let raw = "";
  process.stdin.setEncoding("utf8");
  process.stdin.on("data", (chunk) => {
    raw += chunk;
  });
  process.stdin.on("end", () => {
    let event;
    try {
      event = JSON.parse(raw);
    } catch {
      process.exit(0);
    }

    const toolInput = event.tool_input || {};

    const strings = [];
    collectStrings(toolInput, strings);
    if (strings.length === 0) process.exit(0);

    const finding = scan(strings);
    if (finding) {
      process.stderr.write(
        `Blocked by secret-guard: content appears to contain a ${finding}. ` +
          `Store secrets in a local .env file and reference them by variable name.\n`,
      );
      process.exit(2);
    }
  });
}
