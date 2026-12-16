import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";

function run(command, ...args) {
  execFileSync(command, args, { stdio: "inherit" });
}

switch (process.argv[2]) {
  case "frontend":
    if (!["src", "tsconfig.json", "index.html"].some(existsSync)) {
      console.log("SKIP frontend typecheck and build: no app yet.");
      break;
    }
    for (const script of ["typecheck", "build"]) {
      run(process.execPath, process.env.npm_execpath, "run", script);
    }
    break;
  case "rust":
    if (!existsSync("Cargo.toml")) {
      if (existsSync("crates") || existsSync("src-tauri")) {
        throw new Error("Missing root Cargo.toml");
      }
      console.log("SKIP Rust checks: no workspace yet.");
      break;
    }
    run("cargo", "fmt", "--all", "--", "--check");
    run(
      "cargo",
      "clippy",
      "--locked",
      "--workspace",
      "--all-targets",
      "--",
      "-D",
      "warnings",
    );
    run("cargo", "test", "--locked", "--workspace");
    run("cargo", "build", "--locked", "--workspace");
    break;
  default:
    throw new Error("Expected frontend or rust");
}
