import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { parse } from "yaml";

const workflow = parse(readFileSync(".github/workflows/validate.yml", "utf8"));

test("Windows CI runs the local validation suite on pushes and PRs", () => {
  expect(workflow.on).toEqual(expect.arrayContaining(["push", "pull_request"]));
  expect(workflow.jobs.checks["runs-on"]).toMatch(/^windows-/);
  expect(workflow.jobs.checks.steps).toContainEqual(
    expect.objectContaining({ run: "npm run validate" }),
  );
  expect(workflow.jobs.checks.steps).toContainEqual(
    expect.objectContaining({ run: "npm run tauri build -- --ci" }),
  );
});

test("validation has read-only repository access", () => {
  expect(workflow.permissions).toEqual({ contents: "read" });
  for (const job of Object.values(workflow.jobs)) {
    expect(job.permissions).toBeUndefined();
  }
});
