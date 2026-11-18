# Context Refresh hook: firing evidence

Hook: `.kiro/hooks/context-refresh.json` (trigger `PostCompact`, agent action).

Result: Not observed. The IDE compacts automatically near the context limit and /compact is not an IDE command, so the hook could not be fired on demand in this session. Trigger PostCompact follows the naming of the working hooks; it will be confirmed if it fires during a long session.

Checks that did run: `scripts/hooks-config.test.mjs` (14 tests, including the context-refresh test, written failing first) and `pnpm lint` pass.
