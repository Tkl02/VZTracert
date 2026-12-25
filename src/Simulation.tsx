import { useState } from "react";
import { Activity, Play, Pause, Square, StepForward } from "lucide-react";
import type { Action, Device, Network, Outcome, View } from "./ipc";
import "./simulation.css";
const words = {
  en: {
    run: "Run",
    step: "Next event",
    pause: "Pause",
    stop: "Stop",
    resume: "Resume",
    source: "Source",
    destination: "Destination IPv4",
    gateway: "Default gateway",
    routes: "Static routes",
    invalid: "Invalid IPv4 configuration. Check address, prefix and next hop.",
    events: "Events",
    earlier: "earlier events omitted",
    ready: "Ready to step",
    prefix: "Prefix",
    edit: "Stop before editing",
    filter: "Filter events",
    all: "All",
    save: "Starting saves the project.",
    config: "Configure a computer or server in Edit first.",
    real: "Real time",
    manual: "Step mode",
  },
  pt: {
    run: "Iniciar",
    step: "Próximo evento",
    pause: "Pausar",
    stop: "Parar",
    resume: "Continuar",
    source: "Origem",
    destination: "IPv4 de destino",
    gateway: "Gateway padrão",
    routes: "Rotas estáticas",
    invalid:
      "Configuração IPv4 inválida. Verifique endereço, prefixo e próximo salto.",
    events: "Eventos",
    earlier: "eventos anteriores omitidos",
    ready: "Pronto para avançar",
    prefix: "Prefixo",
    edit: "Pare antes de editar",
    filter: "Filtrar eventos",
    all: "Todos",
    save: "Iniciar salva o projeto.",
    config: "Configure um computador ou servidor em Editar.",
    real: "Tempo real",
    manual: "Por evento",
  },
};
const outcomes: Record<Outcome, [string, string]> = {
  ArpRequest: ["ARP request", "Solicitação ARP"],
  ArpReply: ["ARP reply", "Resposta ARP"],
  Learn: ["ARP entry learned", "Entrada ARP aprendida"],
  Flood: ["Ethernet flood", "Difusão Ethernet"],
  Unicast: ["Ethernet unicast", "Unicast Ethernet"],
  Ignore: ["Frame ignored", "Quadro ignorado"],
  EchoRequest: ["ICMP echo request", "Solicitação de eco ICMP"],
  EchoReply: ["ICMP echo reply", "Resposta de eco ICMP"],
  Respond: ["ICMP request received", "Solicitação ICMP recebida"],
  Success: ["Ping succeeded", "Ping bem-sucedido"],
  NoRoute: ["No route or gateway", "Sem rota ou gateway"],
  Forward: ["IPv4 forwarding", "Encaminhamento IPv4"],
  Send: ["IPv4 sent", "IPv4 enviado"],
  Expired: ["TTL expired", "TTL expirou"],
  Limit: ["Event limit reached", "Limite de eventos atingido"],
  Disconnected: ["Link disconnected", "Cabo desconectado"],
  Unreachable: [
    "ARP unresolved: check IP, gateway and links",
    "ARP sem resposta: verifique IP, gateway e cabos",
  ],
};
export function networkFields(form: FormData, ports: number[]): Network {
  const gateway = String(form.get("gateway") ?? "").trim() || null;
  const interfaces = ports.flatMap((port) => {
    const ip = String(form.get("ip" + port) ?? "").trim();
    if (!ip) return [];
    return [{ port, ip, prefix: Number(form.get("prefix" + port)) }];
  });
  const routes = String(form.get("routes") ?? "")
    .trim()
    .split("\n")
    .filter((s) => s.trim())
    .map((s) => {
      const m = s.trim().match(/^([\d.]+)\/(\d{1,2})\s+([\d.]+)$/);
      if (!m) throw Error("Address");
      return { subnet: m[1], prefix: Number(m[2]), via: m[3] };
    });
  return { interfaces, gateway, routes };
}
export function AddressFields({
  device,
  ports,
  pt,
}: {
  device: Device;
  ports: number[];
  pt: boolean;
}) {
  const t = pt ? words.pt : words.en;
  if (device.kind === "switch") return null;
  return (
    <fieldset className="addresses">
      <legend>IPv4</legend>
      {ports.map((n) => {
        const i = device.network.interfaces.find((i) => i.port === n);
        return (
          <div key={n}>
            <label>
              Eth{n}
              <input
                name={"ip" + n}
                defaultValue={i?.ip}
                placeholder="192.168.1.10"
                maxLength={15}
              />
            </label>
            <label>
              {t.prefix}
              <input
                name={"prefix" + n}
                type="number"
                min="1"
                max="30"
                required
                defaultValue={i?.prefix ?? 24}
              />
            </label>
          </div>
        );
      })}
      {device.kind === "router" ? (
        <label>
          {t.routes}
          <textarea
            name="routes"
            rows={3}
            placeholder="10.0.0.0/24 192.168.1.1"
            defaultValue={device.network.routes
              .map((r) => `${r.subnet}/${r.prefix} ${r.via}`)
              .join("\n")}
          />
        </label>
      ) : (
        <label>
          {t.gateway}
          <input
            name="gateway"
            placeholder="192.168.1.1"
            maxLength={15}
            defaultValue={device.network.gateway ?? ""}
          />
        </label>
      )}
    </fieldset>
  );
}
export function SimulationPanel({
  view,
  pt,
  send,
}: {
  view: View;
  pt: boolean;
  send: (a: Action) => void;
}) {
  const t = pt ? words.pt : words.en;
  const { events, active, running, omitted, run } = view.playback;
  const [filter, setFilter] = useState("");
  const [manual, setManual] = useState(false);
  const devices = view.project.devices;
  const hosts = devices.filter(
    (d) =>
      d.kind !== "switch" &&
      d.kind !== "router" &&
      d.network.interfaces.length > 0,
  );
  const name = (id: number) =>
    devices.find((d) => d.id === id)?.name ?? `#${id}`;
  const label = (o: Outcome) => outcomes[o][pt ? 1 : 0];
  const recent = events.at(-1);
  return (
    <div className="sim-panel">
      <h2>
        <Activity size={18} />
        Ping · ICMP
      </h2>
      {active ? (
        <>
          <p>{t.edit}</p>
          <div className="controls">
            <button
              type="button"
              title={running ? t.pause : t.resume}
              aria-label={running ? t.pause : t.resume}
              onClick={() =>
                send({ type: "control", command: running ? "pause" : "resume" })
              }
            >
              {running ? <Pause /> : <Play />}
            </button>
            <button
              type="button"
              title={t.step}
              aria-label={t.step}
              disabled={running}
              onClick={() => send({ type: "control", command: "step" })}
            >
              <StepForward />
            </button>
            <button
              type="button"
              title={t.stop}
              aria-label={t.stop}
              onClick={() => send({ type: "control", command: "stop" })}
            >
              <Square />
            </button>
          </div>
        </>
      ) : !hosts.length ? (
        <p>{t.config}</p>
      ) : null}
      <form
        hidden={active || !hosts.length}
        onSubmit={(e) => {
          e.preventDefault();
          const f = new FormData(e.currentTarget);
          send({
            type: "ping",
            source: Number(f.get("source")),
            destination: String(f.get("destination")).trim(),
            paused: manual,
          });
        }}
      >
        <label>
          {t.source}
          <select name="source">
            {hosts.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name} · {d.network.interfaces[0].ip}
              </option>
            ))}
          </select>
        </label>
        <label>
          {t.destination}
          <input
            required
            name="destination"
            list="targets"
            placeholder="192.168.1.10"
            maxLength={15}
          />
        </label>
        <datalist id="targets">
          {devices.flatMap((d) =>
            d.network.interfaces.map((i) => (
              <option key={i.ip} value={i.ip}>
                {d.name}
              </option>
            )),
          )}
        </datalist>
        <select
          aria-label={t.run}
          value={manual ? "step" : "real"}
          onChange={(e) => setManual(e.target.value === "step")}
        >
          <option value="real">{t.real}</option>
          <option value="step">{t.manual}</option>
        </select>
        <button type="submit">
          <Play size={15} />
          {t.run}
        </button>
        <p>{t.save}</p>
      </form>
      {run > 0 && (
        <>
          <h3>
            {t.events} · #{run}
          </h3>
          <output>
            {recent ? label(recent.outcome) : active ? t.ready : t.stop}
          </output>
          {omitted > 0 && (
            <p>
              {omitted} {t.earlier}
            </p>
          )}
          <select
            aria-label={t.filter}
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
          >
            <option value="">{t.all}</option>
            {Object.keys(outcomes).map((o) => (
              <option key={o} value={o}>
                {label(o as Outcome)}
              </option>
            ))}
          </select>
          {events
            .filter((e) => !filter || e.outcome === filter)
            .reverse()
            .map((e) => (
              <details key={e.seq}>
                <summary>
                  {e.us / 1000} ms · {name(e.device)}
                  <br />
                  {label(e.outcome)}
                </summary>
                #{e.seq} · {e.from ? `${name(e.from)} → ` : ""}
                {name(e.device)} · {e.target}
              </details>
            ))}
        </>
      )}
    </div>
  );
}
