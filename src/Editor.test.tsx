// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { Editor } from "./Editor";
import { edit, type View } from "./ipc";

vi.mock("./ipc", () => ({ edit: vi.fn() }));
const view: View = {
  project: {
    version: 1,
    topology: 1,
    devices: [
      { id: 1, kind: "pc", name: "Desk", x: 0, y: 0 },
      { id: 2, kind: "switch", name: "Lab", x: 100, y: 0 },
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
