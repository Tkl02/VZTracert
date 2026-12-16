# Contributing to VZTracer

Read [AGENTS.md](AGENTS.md) and the [roadmap](docs/ROADMAP.md) before choosing a change. Use English for code, technical documentation and commits.

## Set up a checkout

Use Git for Windows, Node.js 26 with npm, and stable Rust with the MSVC build tools and Windows SDK for native builds. Run these commands from the repository root in PowerShell.

```powershell
git status -sb
git switch -c chore/example
npm ci
git config --get core.hooksPath
npm run hooks
rustup component add rustfmt clippy
```

Start from an up-to-date main after the tooling lands there. Until then, branch from the reviewed tooling commit. Use a separate worktree if local edits belong to another task. An unset hooks path is normal. Review any existing custom hooks before replacing the local path with `.githooks`. Reinstall with `npm ci` after lockfile changes.

## Validate a change

Run `npm run validate` for the same checks used by Windows CI and pre-commit.

- `npm run format:check` and `npm run lint` check supported source and configuration files with Biome. Markdown and the npm lockfile are excluded.
- `npm test` runs Vitest once. Add focused `*.test.ts` or `*.test.tsx` cases for frontend behavior and regressions.
- `npm run validate:frontend` runs TypeScript and Vite when src, tsconfig.json or index.html exists.
- `npm run validate:rust` checks formatting, denies Clippy warnings, tests and builds the workspace. Commit Cargo.lock alongside the workspace manifest.

During bootstrap, absent application targets produce explicit skips. Remove these skips when adding each target. CI checks the workflow itself with Vitest. Desktop packaging and offline VM verification are separate release checks.

## Commit and request review

Stage specific paths. Inspect `git diff`, `git diff --cached` and `git diff --cached --check`. Validation reads the working tree, so isolate unrelated changes before testing. Fix failures before committing.

Follow the [commit policy](AGENTS.md#git-workflow-and-commit-policy). For example, use `git commit -m "docs(setup): explain Windows prerequisites"`. Commitlint checks structure. Review English and imperative wording manually.

Use the PR template to explain intent, link issues and provide test evidence. Check the Windows job and address review feedback. Keep merging, publishing and releases under explicit maintainer control.
