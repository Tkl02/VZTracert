# VZTracer

VZTracer is an educational network simulator in development for Windows 10 and 11. The current desktop app lets you choose English (US) or Portuguese (Brazil) and a light, dark or system theme. Preferences stay in the local WebView profile. Development and production have separate origins.

Create a single topology with the [desktop editor](docs/EDITOR.md) and run an educational IPv4 ping inside the simulator. See the [roadmap](docs/ROADMAP.md).

## Try a routed ping

1. Open [two-subnets.vztracer](examples/two-subnets.vztracer) and use Save As to make a working copy. Run saves the current document first.
2. Choose Ping, select PC-A and enter `10.0.2.20` for SRV-01. Choose Real time or Step mode and select Run.
3. Inspect ARP, switch forwarding, routing and ICMP events. Pause to step through one event at a time. Stop before changing the topology.
4. Try `10.0.1.11` for same-subnet delivery. Remove the PC-A link and repeat to see a disconnected-link failure.

Use Edit to assign IPv4 addresses and prefixes. For a router, enter one static route per line in the form `10.0.3.0/24 10.0.2.2`. See [simulation scope](docs/SIMULATION.md) for constraints and timing.

## Run locally

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for Node, Rust and Git setup. Install the Windows WebView2 Runtime and Visual Studio C++ build tools with the Windows SDK.

```powershell
npm ci
npm run hooks
npm run tauri dev
```

Development uses Vite on 127.0.0.1 port 1420. The editor requires Tauri for project commands. Open Preferences from the top toolbar to change language and theme.

## Edit a project

Click or drag devices from the palette. Use Connect to join two free Ethernet ports. Click a device to inspect its ports, then use Edit or double-click the device to change its name or coordinates. Drag the background to pan and scroll to zoom. Select a device in the sidebar to center it.

| Shortcut | Action |
| --- | --- |
| Ctrl+N / Ctrl+O | New / Open |
| Ctrl+S / Ctrl+Shift+S | Save / Save As |
| Ctrl+Z / Ctrl+Y or Ctrl+Shift+Z | Undo / Redo |
| Delete / Escape | Remove selected device and its links / clear selection or close dialog |

## Build and verify

Run `npm run validate`, then `npm run tauri build`. Open `target/release/vztracer.exe` on Windows with WebView2 installed. Switch languages and themes, close the window, then reopen the executable and verify both choices persist.

Build tools may download dependencies. The executable embeds the frontend and uses local system fonts. The editor uses a single versioned Tauri command without general filesystem or shell permissions. Installer generation remains disabled. Verify the configured offline WebView2 installer on clean disconnected Windows 10 and 11 VMs before distribution.

## Dependency review

React 19 and React DOM render the local interface. Tailwind 4 runs through Vite at build time. Vitest uses jsdom for DOM tests. These packages use MIT licenses. Tauri 2 and its build tooling offer MIT or Apache-2.0 terms. The initial Windows metadata review also found Unicode, BSD and MPL-2.0 terms among transitive dependencies. Recheck bundled notices and obligations before distribution. The project license awaits owner approval.

The editor uses Lucide React (ISC), the Tauri JavaScript API (MIT or Apache-2.0), rfd (MIT) for native dialogs and tempfile (MIT or Apache-2.0) for atomic replacement. Keep package-lock.json and Cargo.lock under version control. Review upstream maintenance, licensing, compatibility and bundle impact on upgrades.
