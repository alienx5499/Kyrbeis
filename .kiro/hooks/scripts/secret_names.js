// The one rule for secret file names, shared by the hooks (S1).
// Matches any name starting with .env (.env, .env.local, .envrc), *.pem and *.key by base
// name, case-insensitively.
// .env.example holds no secret and is allowed. A `secrets/` directory is not a
// base name, so callers that split paths keep that check.

const SECRET_NAME_RE = /^(\.env.*|.*\.pem|.*\.key)$/i;

function isSecretName(base) {
  if (typeof base !== "string") return false;
  if (base.toLowerCase() === ".env.example") return false;
  return SECRET_NAME_RE.test(base);
}

module.exports = { isSecretName };
