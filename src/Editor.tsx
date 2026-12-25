import {
  Activity,
  Cable,
  ChevronDown,
  ChevronUp,
  FilePlus2,
  FolderOpen,
  Hand,
  Maximize,
  Minus,
  Monitor,
  MousePointer2,
  Network,
  PenLine,
  Plus,
  Redo2,
  Router,
  Save,
  SaveAll,
  Server,
  Settings2,
  Trash2,
  Undo2,
  Unplug,
  X,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  edit,
  type Action,
  type Device,
  type Kind,
  type Point,
  type View,
} from "./ipc";
import { labels } from "./labels";
import "./editor.css";
import { AddressFields, networkFields, SimulationPanel } from "./Simulation";

const icons = { pc: Monitor, router: Router, switch: Network, server: Server };
function Tool({
  icon: Icon,
  title,
  run,
  disabled = false,
  active = false,
}: {
  icon: LucideIcon;
  title: string;
  run: () => void;
  disabled?: boolean;
  active?: boolean;
}) {
  return (
    <button
      type="button"
      aria-label={title}
      title={title}
      onClick={run}
      disabled={disabled}
      className={active ? "active" : ""}
    >
      <Icon size={18} />
    </button>
  );
}

function Modal({
  children,
  title,
  close,
  exit,
}: {
  children: ReactNode;
  title: string;
  close: () => void;
  exit: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog aria-label={title} ref={ref} onCancel={close}>
      <Tool icon={X} title={exit} run={close} />
      {children}
    </dialog>
  );
}

const home = { x: 0, y: 0, z: 1 };
export function Editor({ pt, children }: { pt: boolean; children: ReactNode }) {
  const t = pt ? labels.pt : labels.en;
  const [view, show] = useState<View>();
  const [simulation, toggle] = useState(false);
  const active = view?.playback.active;
  const [error, report] = useState<keyof typeof t>();
  const [selected, select] = useState<number>();
  const [modal, setModal] = useState<"preferences" | "edit" | "connect">();
  const [collapsed, collapse] = useState(false);
  const [hand, pan] = useState(false);
  const [camera, move] = useState(home);
  const canvas = useRef<HTMLDivElement>(null);
  const [preview, drag] = useState<Device>();
  const start = useRef<{
    x: number;
    y: number;
    device?: Device;
    camera: typeof home;
  } | null>(null);
  const busy = useRef(false);
  const devices = view?.project.devices ?? [];
  const links = view?.project.links ?? [];
  const current = devices.find((d) => d.id === selected);
  const byId = (id: number) => devices.find((d) => d.id === id);
  const close = () => {
    setModal(undefined);
    report(undefined);
  };
  const ports = (d: Device) =>
    Array.from(
      { length: view?.catalog.find(([k]) => k === d.kind)?.[1] ?? 0 },
      (_, i) => i + 1,
    );
  function peer(id: number, n: number) {
    for (const l of links) {
      if (l.a.device === id && l.a.port === n) return { end: l.b, link: l.id };
      if (l.b.device === id && l.b.port === n) return { end: l.a, link: l.id };
    }
  }
  function fitCanvas(list = devices) {
    const box = canvas.current;
    if (!box || !list.length) {
      move(home);
      return;
    }
    const xs = list.map((d) => d.x),
      ys = list.map((d) => d.y);
    const left = Math.min(...xs),
      right = Math.max(...xs),
      top = Math.min(...ys),
      bottom = Math.max(...ys);
    const z = Math.min(
      1.3,
      (box.clientWidth - 40) / (right - left + 140),
      (box.clientHeight - 60) / (bottom - top + 140),
    );
    move({ z, x: (-(left + right) * z) / 2, y: (-(top + bottom) * z) / 2 });
  }
  async function send(action: Action) {
    if (active && action.type !== "control" && action.type !== "read") {
      report("Active");
      return;
    }
    if (busy.current) return;
    busy.current = true;
    try {
      const next = await edit(action, pt);
      show(next);
      if (action.type !== "read" && action.type !== "control") close();
      else if (action.type !== "control" || action.command !== "poll")
        report(undefined);
      if (action.type === "add") select(next.project.devices.at(-1)?.id);
      if (["open", "new", "remove", "undo", "redo"].includes(action.type))
        select(undefined);
      if (action.type === "open" || action.type === "new")
        fitCanvas(next.project.devices);
    } catch (e) {
      if (e !== "Cancelled")
        report(
          typeof e === "string" && Object.hasOwn(t, e)
            ? (e as keyof typeof t)
            : action.type === "update"
              ? "Address"
              : "unavailable",
        );
    } finally {
      busy.current = false;
    }
  }
  useEffect(() => {
    let active = true;
    edit({ type: "read" }, pt).then(
      (v) => {
        if (active) show(v);
      },
      () => {
        if (active) report("unavailable");
      },
    );
    return () => {
      active = false;
    };
  }, [pt]);
  useEffect(() => {
    if (!view?.playback.running) return;
    const timer = window.setInterval(() => {
      if (busy.current) return;
      busy.current = true;
      edit({ type: "control", command: "poll" }, pt)
        .then(show, () => report("Worker"))
        .finally(() => {
          busy.current = false;
        });
    }, 100);
    return () => window.clearInterval(timer);
  }, [view?.playback.running, pt]);
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (modal || !view) return;
      if (
        e.target instanceof HTMLElement &&
        e.target.matches("input,select,textarea")
      )
        return;
      const k = e.key.toLowerCase();
      if (e.ctrlKey) {
        const type = (
          {
            s: "save",
            o: "open",
            n: "new",
            y: "redo",
            z: e.shiftKey ? "redo" : "undo",
          } as const
        )[k as "s" | "o" | "n" | "y" | "z"];
        if (!type) return;
        e.preventDefault();
        void send(type === "save" ? { type, choose: e.shiftKey } : { type });
      } else if (k === "delete" && current)
        void send({ type: "remove", id: current.id });
      else if (k === "escape") {
        select(undefined);
        close();
      }
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  function zoom(factor: number, x = 0, y = 0) {
    const z = Math.max(0.1, Math.min(3, camera.z * factor));
    move({
      x: x + ((camera.x - x) * z) / camera.z,
      y: y + ((camera.y - y) * z) / camera.z,
      z,
    });
  }
  function add(kind: Kind, pos?: Point) {
    const rect = canvas.current?.getBoundingClientRect();
    if (!rect) return;
    const x = pos ? pos.x - rect.left - rect.width / 2 : 0,
      y = pos ? pos.y - rect.top - rect.height / 2 : 0;
    let px = Math.round((x - camera.x) / camera.z),
      py = Math.round((y - camera.y) / camera.z);
    if (!pos) {
      const cols = Math.max(1, Math.floor(rect.width / 140));
      for (
        let i = 0;
        i < devices.length + 2 &&
        devices.some(
          (d) => Math.abs(d.x - px) < 100 && Math.abs(d.y - py) < 90,
        );
        i++
      ) {
        px = Math.round(
          (((i % cols) - (cols - 1) / 2) * 130 - camera.x) / camera.z,
        );
        py = Math.round(
          ((Math.floor(i / cols) + 1) * 110 - rect.height / 2 - camera.y) /
            camera.z,
        );
      }
    }
    void send({ type: "add", kind, x: px, y: py });
  }
  const alert = error && <p role="alert">{t[error]}</p>;
  if (!view)
    return (
      <div className="loading">
        {alert || t.loading}
        {error && (
          <button type="button" onClick={() => send({ type: "read" })}>
            {t.retry}
          </button>
        )}
      </div>
    );
  const freePorts = devices.flatMap((d) =>
    ports(d)
      .filter((n) => !peer(d.id, n))
      .map((n) => ({
        device: d.id,
        value: `${d.id}:${n}`,
        label: `${d.name} · #${d.id} / Eth${n}`,
      })),
  );
  const options = freePorts.map((p) => (
    <option key={p.value} value={p.value}>
      {p.label}
    </option>
  ));
  const endpoint = (v: string) => {
    const [device, port] = v.split(":").map(Number);
    return { device, port };
  };
  const position = (id: number) => (preview?.id === id ? preview : byId(id));
  return (
    <div className="studio">
      <header>
        <strong>
          <Network size={20} />
          VZTracer
        </strong>
        <Tool
          icon={FilePlus2}
          title={t.new}
          run={() => send({ type: "new" })}
        />
        <Tool
          icon={FolderOpen}
          title={t.open}
          run={() => send({ type: "open" })}
        />
        <Tool
          icon={Save}
          title={t.save}
          run={() => send({ type: "save", choose: false })}
        />
        <Tool
          icon={SaveAll}
          title={t.as}
          run={() => send({ type: "save", choose: true })}
        />
        <span title={view.dirty ? t.changed : undefined}>
          {view.dirty ? "● " : ""}
          {view.file ?? t.title}
        </span>
        <Tool
          icon={Undo2}
          title={t.undo}
          disabled={!view.undo}
          run={() => send({ type: "undo" })}
        />
        <Tool
          icon={Redo2}
          title={t.redo}
          disabled={!view.redo}
          run={() => send({ type: "redo" })}
        />
        <button
          type="button"
          className="ping-tab"
          aria-label={simulation ? t.logical : "Ping"}
          aria-pressed={simulation}
          onClick={() => toggle(!simulation)}
        >
          <Activity size={18} />
          {simulation ? t.logical : "Ping"}
        </button>
        <Tool
          icon={Settings2}
          title={t.pref}
          run={() => setModal("preferences")}
        />
      </header>
      <div className="work">
        <div
          role="application"
          aria-label={t.logical}
          className="board"
          ref={canvas}
          style={{
            backgroundPosition: `${camera.x}px ${camera.y}px`,
            cursor: hand ? "grab" : "default",
          }}
          onDragOver={(e) => e.preventDefault()}
          onDrop={(e) => {
            e.preventDefault();
            const kind = view.catalog.find(
              ([k]) => k === e.dataTransfer.getData("text/plain"),
            )?.[0];
            if (kind) add(kind, { x: e.clientX, y: e.clientY });
          }}
          onWheel={(e) => {
            const b = e.currentTarget.getBoundingClientRect();
            zoom(
              e.deltaY < 0 ? 1.15 : 1 / 1.15,
              e.clientX - b.left - b.width / 2,
              e.clientY - b.top - b.height / 2,
            );
          }}
          onPointerDown={(e) => {
            if (e.button !== 0) return;
            const node = (e.target as Element).closest<HTMLButtonElement>(
              "[data-node]",
            );
            const device =
              hand || active ? undefined : byId(Number(node?.dataset.node));
            select(device?.id);
            (node ?? e.currentTarget).setPointerCapture(e.pointerId);
            start.current = { x: e.clientX, y: e.clientY, device, camera };
          }}
          onPointerMove={(e) => {
            const s = start.current;
            if (!s) return;
            const x = e.clientX - s.x,
              y = e.clientY - s.y;
            if (s.device)
              drag({
                ...s.device,
                x: s.device.x + Math.round(x / s.camera.z),
                y: s.device.y + Math.round(y / s.camera.z),
              });
            else move({ ...s.camera, x: s.camera.x + x, y: s.camera.y + y });
          }}
          onPointerCancel={() => {
            start.current = null;
            drag(undefined);
          }}
          onPointerUp={() => {
            if (preview)
              void send({
                type: "update",
                id: preview.id,
                name: preview.name,
                x: preview.x,
                y: preview.y,
              });
            start.current = null;
            drag(undefined);
          }}
        >
          {!devices.length && (
            <div className="welcome">
              <Network size={34} />
              <h2>{t.empty}</h2>
              {t.hint}
            </div>
          )}
          <div
            className="world"
            style={{
              transform:
                "translate(" +
                camera.x +
                "px," +
                camera.y +
                "px) scale(" +
                camera.z +
                ")",
            }}
          >
            <svg aria-hidden="true" width="1" height="1" overflow="visible">
              {links.map((l) => {
                const a = position(l.a.device),
                  b = position(l.b.device);
                return (
                  a &&
                  b && (
                    <line
                      key={l.id}
                      x1={a.x}
                      y1={a.y}
                      x2={b.x}
                      y2={b.y}
                      strokeWidth="3"
                      stroke={
                        selected === a.id || selected === b.id
                          ? "#1877ff"
                          : "#8095b0"
                      }
                    />
                  )
                );
              })}
            </svg>
            {devices.map((d) => {
              const Icon = icons[d.kind],
                pos = position(d.id) ?? d;
              return (
                <button
                  type="button"
                  data-node={d.id}
                  key={d.id}
                  className={selected === d.id ? "node active" : "node"}
                  style={{ left: pos.x, top: pos.y }}
                  onClick={() => {
                    if (!hand) select(d.id);
                  }}
                  onDoubleClick={() => {
                    if (!hand && !active) {
                      select(d.id);
                      setModal("edit");
                    }
                  }}
                  title={d.name}
                >
                  <Icon size={28} />
                  <span>
                    {d.name}
                    <small>
                      {d.network.interfaces.map((i) => i.ip).join(" · ")}
                    </small>
                  </span>
                </button>
              );
            })}
          </div>
        </div>
        <div className="float tools">
          <Tool
            icon={MousePointer2}
            title={t.select}
            active={!hand}
            run={() => pan(false)}
          />
          <Tool
            icon={Hand}
            title={t.hand}
            active={hand}
            run={() => pan(true)}
          />
        </div>
        <div className="float zoom">
          <Tool icon={Minus} title={t.zoomOut} run={() => zoom(1 / 1.2)} />
          {Math.round(camera.z * 100)}%
          <Tool icon={Plus} title={t.zoomIn} run={() => zoom(1.2)} />
          <Tool icon={Maximize} title={t.fit} run={() => fitCanvas()} />
        </div>
        <div className="badge">{t.logical}</div>
      </div>
      <aside hidden={!simulation}>
        <SimulationPanel view={view} pt={pt} send={send} />
      </aside>
      <aside hidden={simulation}>
        <h2>
          <Network size={17} />
          {t.logical}
        </h2>
        <div className="totals">
          <div>
            {t.devices}
            <b>{devices.length}</b>
          </div>
          <div>
            {t.links}
            <b>{links.length}</b>
          </div>
        </div>
        {current ? (
          <>
            <h2 className="truncate">{current.name}</h2>
            <p>
              {t[current.kind]} · #{current.id}
            </p>
            <div className="ops">
              <button
                type="button"
                disabled={active}
                onClick={() => setModal("edit")}
              >
                <PenLine size={15} />
                {t.edit}
              </button>
              <Tool
                icon={Trash2}
                title={t.remove}
                run={() => send({ type: "remove", id: current.id })}
              />
            </div>
            <h3>{t.ports}</h3>
            {ports(current).map((n) => {
              const other = peer(current.id, n);
              return (
                <div key={n} className="port">
                  Eth{n}
                  <span>
                    {other
                      ? `${byId(other.end.device)?.name} / Eth${other.end.port}`
                      : t.free}
                  </span>
                  {other && (
                    <Tool
                      icon={Unplug}
                      title={`${t.remove} Eth${n}`}
                      run={() => send({ type: "disconnect", id: other.link })}
                    />
                  )}
                </div>
              );
            })}
          </>
        ) : (
          <p>{t.pick}</p>
        )}
        <h3>{t.devices}</h3>
        {devices.map((d) => {
          const Icon = icons[d.kind];
          return (
            <button
              type="button"
              className={selected === d.id ? "row active" : "row"}
              key={d.id}
              onClick={() => {
                select(d.id);
                move({ z: 1, x: -d.x, y: -d.y });
              }}
            >
              <Icon size={18} />
              <span>{d.name}</span>#{d.id}
            </button>
          );
        })}
      </aside>
      <div className="palette" inert={active}>
        <div>
          <h3>{t.devices}</h3>
          <Tool
            icon={collapsed ? ChevronUp : ChevronDown}
            title={t.devices}
            run={() => collapse(!collapsed)}
          />
        </div>
        {!collapsed && (
          <div>
            {view.catalog.map(([kind, count]) => {
              const Icon = icons[kind];
              return (
                <button
                  type="button"
                  key={kind}
                  draggable
                  onDragStart={(e) =>
                    e.dataTransfer.setData("text/plain", kind)
                  }
                  onClick={() => add(kind)}
                  title={`${count} × Ethernet`}
                >
                  <Icon size={24} />
                  {t[kind]}
                </button>
              );
            })}
            <button
              type="button"
              disabled={new Set(freePorts.map((p) => p.device)).size < 2}
              onClick={() => setModal("connect")}
            >
              <Cable size={24} />
              {t.connect}
            </button>
          </div>
        )}
      </div>
      <footer>
        {t.local}
        <span>
          {devices.length} {t.devices} · {links.length} {t.links}
        </span>
      </footer>
      {!modal && error && (
        <button type="button" className="toast" onClick={close}>
          {alert}
          <X size={16} />
        </button>
      )}
      {modal && (
        <Modal
          title={
            modal === "preferences"
              ? t.pref
              : modal === "edit"
                ? t.edit
                : t.connect
          }
          exit={t.close}
          close={close}
        >
          {modal === "preferences" ? (
            children
          ) : (
            <form
              onSubmit={(e) => {
                e.preventDefault();
                const data = new FormData(e.currentTarget);
                if (modal === "edit" && current) {
                  let network: ReturnType<typeof networkFields>;
                  try {
                    network = networkFields(data, ports(current));
                  } catch {
                    report("Address");
                    return;
                  }
                  void send({
                    type: "update",
                    network,
                    id: current.id,
                    name: String(data.get("name")),
                    x: Number(data.get("x")),
                    y: Number(data.get("y")),
                  });
                }
                if (modal === "connect")
                  void send({
                    type: "connect",
                    a: endpoint(String(data.get("a"))),
                    b: endpoint(String(data.get("b"))),
                  });
              }}
            >
              <h2>
                {modal === "edit"
                  ? `${t.edit} · ${current?.name}`
                  : `${t.connect} · Ethernet`}
              </h2>
              {modal === "edit" && current ? (
                <>
                  <label>
                    {t.name}
                    <input
                      name="name"
                      required
                      maxLength={48}
                      defaultValue={current.name}
                    />
                  </label>
                  <AddressFields
                    device={current}
                    ports={ports(current)}
                    pt={pt}
                  />
                  {(["x", "y"] as const).map((axis) => (
                    <label key={axis}>
                      {axis.toUpperCase()}
                      <input
                        name={axis}
                        type="number"
                        required
                        min={-100000}
                        max={100000}
                        defaultValue={current[axis]}
                      />
                    </label>
                  ))}
                </>
              ) : (
                <>
                  <label>
                    {t.source}
                    <select
                      required
                      name="a"
                      defaultValue={
                        freePorts.find((p) => p.device === selected)?.value
                      }
                    >
                      {options}
                    </select>
                  </label>
                  <label>
                    {t.target}
                    <select required name="b" defaultValue="">
                      <option value="" disabled>
                        —
                      </option>
                      {options}
                    </select>
                  </label>
                </>
              )}
              {alert}
              <div className="actions">
                <button type="button" onClick={close}>
                  {t.cancel}
                </button>
                <button type="submit">{t.apply}</button>
              </div>
            </form>
          )}
        </Modal>
      )}
    </div>
  );
}
