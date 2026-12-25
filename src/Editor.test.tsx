// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { Editor } from "./Editor";
import { edit, type View } from "./ipc";

vi.mock("./ipc", () => ({ edit: vi.fn() }));
const view: View = {
  playback: {
    active: false,
    running: false,
    run: 0,
    topology: 0,
    omitted: 0,
    events: [],
  },
  project: {
    version: 2,
    topology: 1,
    devices: [
      {
        id: 1,
        kind: "pc",
        name: "Desk",
        x: 0,
        y: 0,
        network: {
          interfaces: [{ port: 1, ip: "10.0.0.1", prefix: 24 }],
          gateway: null,
          routes: [],
        },
      },
      {
        id: 2,
        kind: "switch",
        name: "Lab",
        x: 100,
        y: 0,
        network: { interfaces: [], gateway: null, routes: [] },
      },
    ],
    links: [
      {
        id: 1,
        a: { device: 1, port: 1 },
        b: { device: 2, port: 2 },
        medium: "ethernet",
      },
    ],
  },
  catalog: [
    ["pc", 1],
    ["switch", 8],
  ],
  file: null,
  dirty: true,
  undo: true,
  redo: false,
};
const host = document.createElement("div");
let root: ReturnType<typeof createRoot>;
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.mocked(edit).mockResolvedValue(view);
  root = createRoot(host);
  await act(async () => root.render(<Editor pt={true}>{null}</Editor>));
});
afterEach(() => {
  act(() => root.unmount());
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

test("renders persisted links and routes deletion through Rust", async () => {
  expect(host.querySelectorAll(".world > svg > line")).toHaveLength(1);
  await act(async () =>
    host.querySelector<HTMLButtonElement>("[data-node]")?.click(),
  );
  expect(host.textContent).toContain("Lab / Eth2");
  await act(async () => {
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Delete" }));
  });
  expect(edit).toHaveBeenLastCalledWith({ type: "remove", id: 1 }, true);
});
test.each([
  ["s", "save"],
  ["z", "undo"],
  ["y", "redo"],
  ["o", "open"],
  ["n", "new"],
])("Ctrl+%s invokes %s", async (key, type) => {
  await act(async () => {
    window.dispatchEvent(new KeyboardEvent("keydown", { key, ctrlKey: true }));
  });
  expect(edit).toHaveBeenLastCalledWith(
    expect.objectContaining({ type }),
    true,
  );
});
test("rejection keeps the last valid view and localizes the error", async () => {
  vi.mocked(edit).mockRejectedValueOnce("Version");
  await act(async () =>
    host.querySelector<HTMLButtonElement>('[title="Abrir"]')?.click(),
  );
  expect(host.textContent).toContain("Versão de projeto incompatível");
  expect(host.textContent).toContain("Desk");
});
test("starts a paused ping, displays the first event and blocks edits", async () => {
  const click = async (selector: string) =>
    act(async () => host.querySelector<HTMLButtonElement>(selector)?.click());
  await click(".ping-tab");
  const form = host.querySelector<HTMLFormElement>(".sim-panel form");
  if (!form) throw Error("missing ping controls");
  const input = form.querySelector("input");
  const mode = form.querySelectorAll("select")[1];
  if (!input) throw Error("missing destination");
  input.value = "10.0.0.2";
  await act(async () => {
    mode.value = "step";
    mode.dispatchEvent(new Event("change", { bubbles: true }));
  });
  const playback = { ...view.playback, active: true, run: 1 };
  vi.mocked(edit).mockResolvedValueOnce({ ...view, playback });
  await act(async () => {
    form.dispatchEvent(
      new Event("submit", { bubbles: true, cancelable: true }),
    );
  });
  expect(edit).toHaveBeenLastCalledWith(
    { type: "ping", source: 1, destination: "10.0.0.2", paused: true },
    true,
  );
  vi.mocked(edit).mockResolvedValueOnce({
    ...view,
    playback: {
      ...playback,
      events: [
        {
          device: 1,
          target: "10.0.0.2",
          seq: 1,
          us: 1000,
          from: null,
          outcome: "ArpRequest",
        },
      ],
    },
  });
  await click('[title="Próximo evento"]');
  await click('[title="Novo"]');
  expect(edit).toHaveBeenLastCalledWith(
    { type: "control", command: "step" },
    true,
  );
  expect(host.querySelector("output")?.textContent).toBe("Solicitação ARP");
  expect(host.querySelector("[role=alert]")?.textContent).toContain("Pare");
});
