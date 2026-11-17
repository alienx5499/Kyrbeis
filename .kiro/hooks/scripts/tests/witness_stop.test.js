// Tests for witness_stop.js and witness_replay_wrap.js (W8.2, W8.3, W8.4).
// Run: node --test .kiro/hooks/scripts/tests/
// Interfaces are documented in helpers.js (WITNESS_BIN, WITNESS_REPLAY_LOG_DIR, cwd).

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { AT_RE, tmpRepo, rmrf, run, event, readLines, stub } = require("./helpers");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitFor(file, ms = 5000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (fs.existsSync(file) && fs.readFileSync(file, "utf8").trim()) return true;
    await sleep(50);
  }
  return false;
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

// Node has no getpgid; read the process group with ps (POSIX only).
function pgidOf(pid) {
  return Number(
    execFileSync("ps", ["-o", "pgid=", "-p", String(pid)], { encoding: "utf8" }).trim(),
  );
}

const posix = process.platform !== "win32";

test("stop_spawns_detached_and_returns", {
  skip: posix ? false : "process groups are read with ps, which needs a POSIX system",
}, async () => {
  const root = tmpRepo();
  const bin = tmpRepo();
  const marker = path.join(bin, "marker");
  // The stub is the `witness` binary on PATH: it records pid and process group, then sleeps.
  // It sleeps far longer than the bound below, so a hook that waited would fail, while a busy CPU would not.
  stub(bin, "witness", `echo "$$ $(ps -o pgid= -p $$ | tr -d ' ')" > "${marker}"\nsleep 10`);
  let stubPid;
  try {
    const res = await run("witness_stop.js", {
      cwd: root,
      stdin: event(root, {}, { hook_event_name: "stop" }),
      env: {
        PATH: bin + path.delimiter + process.env.PATH,
        WITNESS_BIN: path.join(bin, "witness"),
      },
    });
    assert.equal(res.code, 0);
    assert.ok(res.ms < 5000, `returned in ${res.ms} ms`);
    assert.ok(await waitFor(marker), "replay command was started");
    const [pid, pgid] = fs.readFileSync(marker, "utf8").trim().split(" ").map(Number);
    stubPid = pid;
    assert.ok(alive(pid), "child still running after the script returned");
    const testPgid = pgidOf(process.pid);
    assert.ok(Number.isInteger(testPgid) && testPgid > 0, "test process group was read");
    assert.ok(Number.isInteger(pgid) && pgid > 0, "child process group was recorded");
    assert.notEqual(pgid, testPgid, "child is not in the test's process group");
    assert.notEqual(pgid, res.pid, "child is not in the stop script's process group");
  } finally {
    if (stubPid) {
      try {
        process.kill(stubPid, "SIGKILL");
      } catch {}
    }
    rmrf(root);
    rmrf(bin);
  }
});

async function wrap(root, env) {
  const res = await run("witness_replay_wrap.js", { cwd: root, env });
  assert.equal(res.code, 0);
  return readLines(path.join(root, "witness.replay.log"));
}

test("replay_failure_logged", async () => {
  const root = tmpRepo();
  const bin = tmpRepo();
  try {
    const failing = stub(bin, "failing", 'echo "LEAKED-STDERR $LEAK_ME" >&2\nexit 3');
    let lines = await wrap(root, { WITNESS_BIN: failing, LEAK_ME: "ENV-SECRET-VALUE" });
    assert.equal(lines.length, 1);
    let entry = JSON.parse(lines[0]);
    assert.deepEqual(Object.keys(entry), ["kind", "at"]);
    assert.equal(entry.kind, "replay_failed");
    assert.match(entry.at, AT_RE);

    lines = await wrap(root, {
      WITNESS_BIN: path.join(bin, "does-not-exist"),
      LEAK_ME: "ENV-SECRET-VALUE",
    });
    assert.equal(lines.length, 2);
    entry = JSON.parse(lines[1]);
    assert.deepEqual(Object.keys(entry), ["kind", "at"]);
    assert.equal(entry.kind, "spawn_failed");
    assert.match(entry.at, AT_RE);

    const text = fs.readFileSync(path.join(root, "witness.replay.log"), "utf8");
    assert.ok(!text.includes("LEAKED-STDERR"));
    assert.ok(!text.includes("ENV-SECRET-VALUE"));
    assert.ok(!text.includes(bin));

    // a successful replay logs nothing
    const ok = stub(bin, "ok", "exit 0");
    lines = await wrap(root, { WITNESS_BIN: ok });
    assert.equal(lines.length, 2);

    // WITNESS_REPLAY_LOG_DIR redirects the log
    const logDir = path.join(bin, "logs");
    fs.mkdirSync(logDir);
    await run("witness_replay_wrap.js", {
      cwd: root,
      env: { WITNESS_BIN: failing, WITNESS_REPLAY_LOG_DIR: logDir },
    });
    assert.equal(readLines(path.join(logDir, "witness.replay.log")).length, 1);
  } finally {
    rmrf(root);
    rmrf(bin);
  }
});

test("hook_always_exits_zero (witness_stop.js and witness_replay_wrap.js)", async () => {
  const root = tmpRepo();
  const bin = tmpRepo();
  try {
    const failing = stub(bin, "failing", "exit 1");
    const env = { WITNESS_BIN: failing };
    // The detached replays started by witness_stop.js write their log asynchronously;
    // send them to their own directory so they cannot race with the log-path checks below.
    const stopLogs = path.join(bin, "stop-logs");
    fs.mkdirSync(stopLogs);
    const stopEnv = { ...env, WITNESS_REPLAY_LOG_DIR: stopLogs };
    for (const stdin of ["", "not json", "{", "null", '{"cwd":42}']) {
      const res = await run("witness_stop.js", { cwd: root, stdin, env: stopEnv });
      assert.equal(res.code, 0, `stdin=${JSON.stringify(stdin)}`);
    }
    // unwritable replay log: the log path is a directory
    fs.mkdirSync(path.join(root, "witness.replay.log"));
    const res = await run("witness_replay_wrap.js", { cwd: root, env });
    assert.equal(res.code, 0);
    // log directory that does not exist
    const res2 = await run("witness_replay_wrap.js", {
      cwd: root,
      env: { ...env, WITNESS_REPLAY_LOG_DIR: path.join(bin, "missing", "dir") },
    });
    assert.equal(res2.code, 0);
    // stop with a repo root that does not exist
    const res3 = await run("witness_stop.js", {
      cwd: root,
      stdin: event(path.join(bin, "nope"), {}),
      env: stopEnv,
    });
    assert.equal(res3.code, 0);
  } finally {
    rmrf(root);
    rmrf(bin);
  }
});
