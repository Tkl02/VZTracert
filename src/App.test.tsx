// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "./App";
import type { ReactNode } from "react";

vi.mock("./Editor", () => ({
  Editor: ({ children }: { children: ReactNode }) => children,
}));

const host = document.createElement("div");
let root: ReturnType<typeof createRoot>;
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  localStorage.clear();
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});
function mount() {
  act(() => root.render(<App />));
}

test("changes language and restores theme and language on restart", () => {
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
  mount();
  expect(host.textContent).toContain("Preferences");
  const select = host.querySelector("select");
  if (!select) throw Error("Missing language control");
  act(() => {
    select.value = "pt-BR";
    select.dispatchEvent(new Event("change", { bubbles: true }));
  });
  const radios = host.querySelectorAll("input");
  for (const [i, theme] of ["light", "dark"].entries()) {
    act(() => radios[i + 1].click());
    expect(document.documentElement.dataset.theme).toBe(theme);
  }
  act(() => root.unmount());
  root = createRoot(host);
  mount();
  expect(document.documentElement.lang).toBe("pt-BR");
  expect(host.textContent).toContain("Preferências");
  expect(document.documentElement.dataset.theme).toBe("dark");
});

test.each(["{", "null", '{"locale":"fr","theme":42}'])(
  "falls back to system for %s",
  (raw) => {
    localStorage.setItem("vztracer.preferences", raw);
    mount();
    expect(document.documentElement.dataset.theme).toBe("system");
  },
);

test("reports unavailable storage", () => {
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("quota");
  });
  mount();
  expect(host.querySelector("[role=alert]")).toBeTruthy();
});
