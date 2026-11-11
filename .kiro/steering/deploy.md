---
inclusion: auto
name: deploy
description: Use when deploying Kyrbeis or changing hosting, environment variables, uptime checks, Render, Neon, Vercel or the public mirror repository.
---
# Deploy

- API: one always-on Render web service running `kyrbeis-api` on the paid 0.5 CPU / 512 MB compute plan (a free instance sleeps and would stop the anchoring loops). Database: Neon Postgres, with a separate role for the sandbox. Console and app frontends: Vercel.
- Configuration comes only from environment variables (`DATABASE_URL`, `KYRBEIS_SANDBOX_DATABASE_URL`, `KYRBEIS_MIRROR_REPO`, `KYRBEIS_MIRROR_TOKEN`, `OTS_CALENDARS`); never commit their values.
- The live site must stay free and reachable at all times: an uptime check every 5 minutes, Neon autosuspend tested so the first request after idle still answers.
- The public mirror repository (`kyrbeis-mirror`) and this repository become public on the same day.
- After any deploy, run the end-to-end check from a phone: record a fact, verify it, open a proof, and run the tamper check.
