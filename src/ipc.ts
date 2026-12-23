import { invoke } from "@tauri-apps/api/core";
export type Kind = "pc" | "server" | "router" | "switch";
export type Point = { x: number; y: number };
export type Device = Point & { id: number; kind: Kind; name: string };
export type Port = { device: number; port: number };
export type Link = { id: number; a: Port; b: Port; medium: "ethernet" };
export type View = {
  project: { version: 1; topology: number; devices: Device[]; links: Link[] };
  catalog: [Kind, number][];
  undo: boolean;
  redo: boolean;
  dirty: boolean;
  file: string | null;
};
export type Action =
  | { type: "read" | "new" | "open" | "undo" | "redo" }
  | { type: "save"; choose: boolean }
  | ({ type: "add"; kind: Kind } & Point)
  | ({ type: "update"; id: number; name: string } & Point)
  | { type: "remove" | "disconnect"; id: number }
  | { type: "connect"; a: Port; b: Port };
export const edit = (action: Action, pt: boolean) =>
  invoke<View>("editor_v1", { action, pt });
