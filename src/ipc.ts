import { invoke } from "@tauri-apps/api/core";
export type Kind = "pc" | "server" | "router" | "switch";
export type Point = { x: number; y: number };
export type Device = Point & {
  id: number;
  kind: Kind;
  name: string;
  network: Network;
};
export type Port = { device: number; port: number };
export type Link = { id: number; a: Port; b: Port; medium: "ethernet" };
export type View = {
  playback: Playback;
  project: { version: 2; topology: number; devices: Device[]; links: Link[] };
  catalog: [Kind, number][];
  undo: boolean;
  redo: boolean;
  dirty: boolean;
  file: string | null;
};
export type Action =
  | { type: "ping"; source: number; destination: string; paused: boolean }
  | { type: "control"; command: Control }
  | { type: "read" | "new" | "open" | "undo" | "redo" }
  | { type: "save"; choose: boolean }
  | ({ type: "add"; kind: Kind } & Point)
  | ({ type: "update"; id: number; name: string; network?: Network } & Point)
  | { type: "remove" | "disconnect"; id: number }
  | { type: "connect"; a: Port; b: Port };
export const edit = (action: Action, pt: boolean) =>
  invoke<View>("editor_v1", { action, pt });
export type Interface = { port: number; ip: string; prefix: number };
export type Network = {
  interfaces: Interface[];
  gateway: string | null;
  routes: { subnet: string; prefix: number; via: string }[];
};
export type Outcome =
  | "ArpRequest"
  | "ArpReply"
  | "EchoRequest"
  | "EchoReply"
  | "Learn"
  | "Unicast"
  | "Flood"
  | "Forward"
  | "Respond"
  | "Send"
  | "Ignore"
  | "Disconnected"
  | "NoRoute"
  | "Expired"
  | "Limit"
  | "Unreachable"
  | "Success";
export type Playback = {
  active: boolean;
  running: boolean;
  run: number;
  topology: number;
  omitted: number;
  events: {
    seq: number;
    us: number;
    device: number;
    from: number | null;
    outcome: Outcome;
    target: string;
  }[];
};
export type Control = "poll" | "pause" | "resume" | "step" | "stop";
