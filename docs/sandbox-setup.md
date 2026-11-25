# Sandbox setup: the one-time login password

The sandbox lets a visitor create a throwaway ledger and watch Kyrbeis detect a change made by a database role with write rights. Kyrbeis detects such changes; it does not prevent them. The sandbox ledger is never anchored to Bitcoin and is deleted within 24 hours.

Migration `0003_sandbox.sql` creates the `sandbox` schema and the `sandbox_tamper` role, and fences the role to `SELECT` and `UPDATE (canonical_bytes)` on `sandbox.revisions`. It sets **no password**, so the role cannot log in until you set one once per database. This page lists the steps for each place. Nothing here contains a password, a URL with credentials or a token; every value is written as a variable name and lives only in a gitignored `.env`, a dashboard or a CI secret store.

Variables used:

| Name | Meaning |
|---|---|
| `DATABASE_URL` | App-role connection used by the API and the migration |
| `KYRBEIS_SANDBOX_DATABASE_URL` | Connection for the `sandbox_tamper` login. Unset means `POST /sandbox` answers 503 `sandbox_disabled` |
| `KYRBEIS_SANDBOX_PROXY_KEY` | API only: shared secret (32 bytes or more) that lets the Agent Witness route name the visitor address for the per-visitor limit. Unset or shorter means the header is ignored |
| `SANDBOX_PROXY_KEY` | Agent Witness on Vercel only (server side): the same secret, sent with the visitor address on `POST /sandbox` |
| `PW` | The generated password, held only in a shell variable |

## Local

1. Start Postgres and set `DATABASE_URL` in your gitignored `.env`.
2. Run the migration (safe to run more than once):

   ```sh
   cargo test -p kyrbeis-pg --test it migration::
   ```

3. Set the password once. Generate it into a shell variable and feed the statement to `psql` on stdin, so the value is not written to a file. `psql` quotes the value itself:

   ```sh
   PW="$(openssl rand -hex 16)"
   echo "ALTER ROLE sandbox_tamper PASSWORD :'pw'" | psql "$DATABASE_URL" -v pw="$PW"
   ```

4. Build the URL for the `sandbox_tamper` login from your host, port and database name, using `$PW` as its password, and write it to `.env` as `KYRBEIS_SANDBOX_DATABASE_URL`. Then unset `PW` (`unset PW`).
5. Check that `.env` is gitignored (`git check-ignore .env`). Never commit it, and never paste the URL into an issue or a doc.

## Neon

1. Use the **direct (unpooled) endpoint** for `DATABASE_URL`. The sandbox pool runs `SET search_path TO sandbox` on each connection, which is session state, and Neon's pooler can drop it between statements.
2. Run the migration against the database once. Creating the role in SQL needs the `CREATEROLE` privilege, which the default Neon owner role has.
3. Set the `sandbox_tamper` password either in the Neon console (Roles) or in SQL with the same `ALTER ROLE ... PASSWORD :'pw'` command as above, run against the direct endpoint.
4. Copy the connection string for `sandbox_tamper` from the console and keep it only as `KYRBEIS_SANDBOX_DATABASE_URL` in the places below. The direct endpoint is the safer choice here too.
5. The migration revokes `PUBLIC` on schema `public`. That can break a login role other than the migrating one. If you use another role on this database, grant it what it needs after the migration.

## Render

1. In the dashboard, open the API service, Environment.
2. Set `DATABASE_URL` (direct Neon endpoint) and `KYRBEIS_SANDBOX_DATABASE_URL`. In `render.yaml` both are declared with `sync: false`, so Render asks for the values in the dashboard and the file holds none.
3. Redeploy. With `KYRBEIS_SANDBOX_DATABASE_URL` empty the API starts normally and the sandbox stays off. A wrong password does not stop startup; it shows as `internal` on `POST /sandbox` only.

## CI

CI needs no stored password. The Postgres service runs with trust auth and a `DATABASE_URL` without a password, and the workflow makes a random one at run time:

1. `PW=$(openssl rand -hex 16)`
2. `echo "::add-mask::$PW"` so the runner hides it in logs.
3. `psql -v pw="$PW"` runs `CREATE ROLE sandbox_tamper LOGIN PASSWORD :'pw'` (statement fed on stdin).
4. The sandbox URL, built from the `sandbox_tamper` login and `$PW`, is appended to `$GITHUB_ENV` as `KYRBEIS_SANDBOX_DATABASE_URL`.
5. The migration then finds the role and only fences it.

Because the service uses trust auth, the password is set but not checked in CI. The grants still prove the role is confined, which the sandbox tests assert.

## Honest limits

- The role can change `canonical_bytes` on sandbox revisions by design. Verification then reports the change; it does not stop it.
- Sandbox ledgers have no public mirror, so verification shows altered rows and digest mismatches but not deleted rows or a shortened tail.
- If a password or URL is ever written to the repository by mistake, stop, remove it, and rotate the password with the `ALTER ROLE` step above.
