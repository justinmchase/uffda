import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { ok, strictEqual } from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const publishPath = join(root, ".github/workflows/publish.yml");

function jsrPublishScript(yaml: string): string {
  const step = yaml.indexOf("      - name: Publish to JSR\n");
  ok(step >= 0, "Publish to JSR step");
  const run = yaml.indexOf("\n        run: |\n", step);
  ok(run >= 0, "Publish to JSR run script");
  const lines: string[] = [];
  for (const line of yaml
    .slice(run + "\n        run: |\n".length)
    .split("\n")) {
    if (line.startsWith("          ")) {
      lines.push(line.slice(10));
    } else if (line === "") {
      lines.push("");
    } else {
      break;
    }
  }
  return `${lines.join("\n")}\n`;
}

function runScript(
  script: string,
  options: { fails: number; exitCode: number },
): { status: number; stderr: string; calls: number } {
  const dir = mkdtempSync(join(tmpdir(), "jsr-publish-"));
  try {
    const log = join(dir, "calls");
    writeFileSync(log, "");
    const npx = join(dir, "npx");
    writeFileSync(
      npx,
      `#!/usr/bin/env bash
echo actorNotScopeMember >&2
printf 'x\\n' >> ${JSON.stringify(log)}
count=$(grep -c x ${JSON.stringify(log)} || true)
if [[ "$count" -le "\${PUBLISH_FAILS}" ]]; then
  exit "\${PUBLISH_EXIT}"
fi
exit 0
`,
    );
    chmodSync(npx, 0o755);
    const scriptPath = join(dir, "publish.sh");
    writeFileSync(scriptPath, script);
    const result = spawnSync("bash", [scriptPath], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${dir}${delimiter}${process.env.PATH ?? ""}`,
        PUBLISH_FAILS: String(options.fails),
        PUBLISH_EXIT: String(options.exitCode),
      },
    });
    ok(result.error == null, result.error?.message);
    const calls = readFileSync(log, "utf8").split("\n").filter(Boolean).length;
    return { status: result.status ?? -1, stderr: result.stderr ?? "", calls };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("req:cli-distribution-009 - failed jsr publish exits with the publish status", () => {
  const yaml = readFileSync(publishPath, "utf8");
  const jsrJob = yaml.slice(yaml.indexOf("\n  jsr:\n"));
  ok(jsrJob.includes("contents: read"));
  ok(jsrJob.includes("id-token: write"));
  ok(!jsrJob.includes("JSR_TOKEN"));
  ok(!jsrJob.includes("AUTOMATION_PRIVATE_KEY"));

  const script = jsrPublishScript(yaml);
  ok(script.includes("set -euo pipefail"));
  ok(!script.includes("if npx jsr publish"));
  ok(script.includes("npx jsr publish || status=$?"));
  ok(script.includes('exit "$status"'));
  ok(script.includes("attempts=5"));
  ok(script.includes("delay=30"));

  const fast = script
    .replaceAll("attempts=5", "attempts=2")
    .replaceAll("delay=30", "delay=0");
  ok(fast.includes("attempts=2"));
  ok(!fast.includes("attempts=5"));
  // Windows CI does not put Bash on Node's PATH. Ubuntu and macOS run the
  // script; the assertions above still check the workflow on every OS.
  if (process.platform === "win32") {
    return;
  }

  const failed = runScript(fast, { fails: 9, exitCode: 17 });
  strictEqual(failed.status, 17);
  strictEqual(failed.calls, 2);
  ok(failed.stderr.includes("last exit 17"));
  ok(failed.stderr.includes("actorNotScopeMember"));

  const recovered = runScript(fast, { fails: 1, exitCode: 17 });
  strictEqual(recovered.status, 0);
  strictEqual(recovered.calls, 2);

  const published = runScript(fast, { fails: 0, exitCode: 17 });
  strictEqual(published.status, 0);
  strictEqual(published.calls, 1);
});
