# VZTracer

VZTracer is an educational network simulator in development for Windows 10 and 11. The current desktop app lets you choose English (US) or Portuguese (Brazil) and a light, dark or system theme. Preferences stay in the local WebView profile. Development and production have separate origins.

Topology editing, simulation and protocols are future milestones. See the [roadmap](docs/ROADMAP.md).

## Run locally

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for Node, Rust and Git setup. Install the Windows WebView2 Runtime and Visual Studio C++ build tools with the Windows SDK.

```powershell
npm ci
npm run hooks
npm run tauri dev
```

Development uses Vite on 127.0.0.1 port 1420. Run `npm run dev` for the browser UI alone. Use Tab to reach the language and appearance controls and arrow keys to change the selection.

## Build and verify

Run `npm run validate`, then `npm run tauri build`. Open `target/release/vztracer.exe` on Windows with WebView2 installed. Switch languages and themes, close the window, then reopen the executable and verify both choices persist.

Build tools may download dependencies. The release executable embeds the frontend and uses local system fonts. No remote content, custom IPC commands or plugin permissions are required. Installer generation is disabled during bootstrap. Verify the configured offline WebView2 installer on clean disconnected Windows 10 and 11 VMs before distribution.

## Dependency review

React 19 and React DOM render the local interface. Tailwind 4 runs through Vite at build time. Vitest uses jsdom for DOM tests. These packages use MIT licenses. Tauri 2 and its build tooling offer MIT or Apache-2.0 terms. The initial Windows metadata review also found Unicode, BSD and MPL-2.0 terms among transitive dependencies. Recheck bundled notices and obligations before distribution. The project license awaits owner approval.

Keep package-lock.json and Cargo.lock under version control. Review upstream maintenance, licensing, compatibility and bundle impact on upgrades.
