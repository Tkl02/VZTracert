import { useLayoutEffect, useState } from "react";
import { Editor } from "./Editor";

const themes = ["system", "light", "dark"] as const;
type Preferences = {
  locale: "pt-BR" | "en-US";
  theme: (typeof themes)[number];
};
const copy = {
  "en-US": {
    title: "Preferences",
    intro: "Customize VZTracer on this device.",
    language: "Language",
    appearance: "Appearance",
    system: "System",
    light: "Light",
    dark: "Dark",
    error: "Local storage unavailable. Changes apply to this session only.",
  },
  "pt-BR": {
    title: "Preferências",
    intro: "Personalize o VZTracer neste dispositivo.",
    language: "Idioma",
    appearance: "Aparência",
    system: "Sistema",
    light: "Claro",
    dark: "Escuro",
    error:
      "Armazenamento local indisponível. As alterações valem apenas nesta sessão.",
  },
};

const key = "vztracer.preferences";
function load(): Preferences {
  const fallback: Preferences = {
    locale: navigator.language.startsWith("pt") ? "pt-BR" : "en-US",
    theme: "system",
  };
  try {
    const value: unknown = JSON.parse(localStorage.getItem(key) ?? "null");
    if (!value || typeof value !== "object") return fallback;
    return {
      locale:
        "locale" in value &&
        (value.locale === "pt-BR" || value.locale === "en-US")
          ? value.locale
          : fallback.locale,
      theme:
        themes.find((t) => "theme" in value && t === value.theme) ?? "system",
    };
  } catch {
    return fallback;
  }
}

export function App() {
  const [prefs, set] = useState(load);
  const [failed, warn] = useState(false);
  const t = copy[prefs.locale];
  useLayoutEffect(() => {
    document.documentElement.lang = prefs.locale;
    document.documentElement.dataset.theme = prefs.theme;
    try {
      localStorage.setItem(key, JSON.stringify(prefs));
      warn(false);
    } catch {
      warn(true);
    }
  }, [prefs]);
  return (
    <Editor pt={prefs.locale === "pt-BR"}>
      <main className="mx-auto w-[92vw] max-w-3xl p-6">
        <header className="mb-6 flex items-center gap-3 text-xl font-bold tracking-tight">
          <svg aria-hidden="true" width="34" height="34" viewBox="0 0 32 32">
            <rect width="32" height="32" rx="8" fill="#1854cd" />
            <path
              d="M7 7 16 25 25 7"
              fill="none"
              stroke="white"
              strokeWidth="4"
            />
          </svg>
          VZTracer
        </header>
        <section className="overflow-hidden rounded-3xl shadow-xl shadow-slate-900/5">
          <div className="banner relative overflow-hidden p-8 text-white">
            <svg
              className="absolute right-0 top-0 h-full max-md:hidden"
              aria-hidden="true"
              viewBox="0 0 260 150"
            >
              <g stroke="#8abaff" strokeWidth="2" fill="none">
                <path d="M0 74H88L150 12V0M88 74l50 50h122M88 74h100l45-45h27M188 74l50 50" />
              </g>
              {[
                [44, 74],
                [138, 124],
                [233, 29],
                [188, 74],
                [88, 74],
              ].map(([x, y], i) => (
                <circle
                  key={x}
                  cx={x}
                  cy={y}
                  r={i === 4 ? 12 : 6}
                  stroke="white"
                  strokeWidth="3"
                  fill={i === 4 ? "#30d4bc" : "#2563eb"}
                />
              ))}
            </svg>
            <h1 className="text-3xl font-semibold tracking-tight">{t.title}</h1>
            <p className="mt-2 text-sm text-blue-100">{t.intro}</p>
          </div>
          <div className="grid gap-7 p-8">
            <label className="flex items-center justify-between font-semibold">
              {t.language}
              <select
                value={prefs.locale}
                onChange={(e) =>
                  set({
                    ...prefs,
                    locale: e.target.value === "pt-BR" ? "pt-BR" : "en-US",
                  })
                }
              >
                <option lang="en-US" value="en-US">
                  English (US)
                </option>
                <option lang="pt-BR" value="pt-BR">
                  Português (Brasil)
                </option>
              </select>
            </label>
            <fieldset className="grid grid-cols-3 gap-3">
              <legend className="mb-3 font-semibold">{t.appearance}</legend>
              {themes.map((theme) => (
                <label className="choice" key={theme}>
                  <span aria-hidden="true" className={theme} />
                  <input
                    type="radio"
                    name="theme"
                    checked={prefs.theme === theme}
                    onChange={() => set({ ...prefs, theme })}
                  />{" "}
                  {t[theme]}
                </label>
              ))}
            </fieldset>
            {failed && <p role="alert">{t.error}</p>}
          </div>
        </section>
      </main>
    </Editor>
  );
}
