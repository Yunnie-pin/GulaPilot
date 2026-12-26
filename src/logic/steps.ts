import {
  AppWindow,
  AppWindowMac,
  ClipboardCopy,
  Copy,
  FilePenLine,
  Lock,
  Moon,
  Power,
  SquareTerminal,
  SquareX,
  TextCursorInput,
  Trash2,
  Usb,
  Volume2,
  BatteryLow,
  Bell,
  CalendarDays,
  CircleHelp,
  Clock,
  Columns2,
  FolderInput,
  Globe,
  Keyboard,
  type LucideIcon,
  Plug,
  Plus,
  Split,
  Timer,
  Variable,
} from "lucide-react"
import type { Action, Macro, Params, Step } from "../api"
import type { Text } from "../text"
import type { Section } from "./draft"
import { hotkeyNames } from "./hotkey"

type FieldKind =
  /** `isPrivate` when it may hold a password or other things that no AI should see. */
  | { kind: "text"; isPrivate?: boolean; optional?: boolean; hint?: keyof Text["valueHints"]; lines?: boolean }
  | { kind: "variable" | "days"; optional?: boolean }
  | { kind: "time" | "hotkey" | "keys" | "program" | "target" | "url" | "folder" | "file" }
  | { kind: "number"; min: number; max: number; scale?: number }
  | { kind: "choice"; options: (keyof Text["options"])[]; fallback?: keyof Text["options"] }

export type Field = FieldKind & { param: string; label: keyof Text["fields"] }

type Definition = {
  icon: LucideIcon
  /** Filled in for a new step. */
  start: Params
  fields: Field[] | ((params: Params) => Field[])
}

const level: Definition = {
  icon: BatteryLow,
  start: { op: "below", percent: "20" },
  fields: [
    { kind: "choice", param: "op", label: "level", options: ["below", "above"] },
    { kind: "number", param: "percent", label: "percent", min: 0, max: 100 },
  ],
}

const plugged: Field = { kind: "choice", param: "state", label: "event", options: ["connected", "disconnected"] }
const program: Field = { kind: "program", param: "program", label: "program" }
const file: Field = { kind: "file", param: "file", label: "file" }
const destination: Field = { kind: "folder", param: "to", label: "to" }

const LAYOUTS = {
  columns: { left: "left", right: "right", percent: "width" },
  rows: { left: "top", right: "bottom", percent: "height" },
} as const

function windowFields({ layout = "columns" }: Params): Field[] {
  const choice: Field = { kind: "choice", param: "layout", label: "layout", options: ["columns", "rows", "full"], fallback: "columns" }
  if (layout === "full") return [choice, { kind: "program", param: "left", label: "program" }]
  const labels = LAYOUTS[layout === "rows" ? "rows" : "columns"]
  return [
    choice,
    { kind: "program", param: "left", label: labels.left },
    { kind: "program", param: "right", label: labels.right },
    { kind: "number", param: "percent", label: labels.percent, min: 10, max: 90 },
  ]
}

const requestFields = ({ method }: Params): Field[] => [
  { kind: "choice", param: "method", label: "method", options: ["GET", "POST"] },
  { kind: "url", param: "url", label: "url" },
  ...(method === "POST" ? [{ kind: "text", param: "body", label: "body", isPrivate: true, optional: true, lines: true, hint: "json" } as const] : []),
  { kind: "text", param: "headers", label: "headers", isPrivate: true, optional: true, lines: true, hint: "headers" },
  { kind: "variable", param: "save_to", label: "saveTo", optional: true },
]

const variableName: Field = { kind: "variable", param: "name", label: "variable" }

export const STEPS: Record<string, Definition> = {
  hotkey: { icon: Keyboard, start: { keys: "" }, fields: [{ kind: "hotkey", param: "keys", label: "keys" }] },
  file_added: {
    icon: FolderInput,
    start: { folder: "{downloads}", pattern: "*.pdf" },
    fields: [
      { kind: "folder", param: "folder", label: "folder" },
      { kind: "text", param: "pattern", label: "pattern", optional: true },
    ],
  },
  time: {
    icon: Clock,
    start: { time: "08:00", days: "MON,TUE,WED,THU,FRI,SAT,SUN" },
    fields: [
      { kind: "time", param: "time", label: "time" },
      { kind: "days", param: "days", label: "days", optional: true },
    ],
  },
  boot: { icon: Power, start: {}, fields: [] },
  program: {
    icon: AppWindow,
    start: { program: "", state: "opened" },
    fields: [program, { kind: "choice", param: "state", label: "event", options: ["opened", "closed"] }],
  },
  charging: { icon: Plug, start: { state: "connected" }, fields: [plugged] },
  drive: { icon: Usb, start: { state: "connected" }, fields: [plugged] },
  battery_level: level,
  day_of_week: {
    icon: CalendarDays,
    start: { days: "MON,TUE,WED,THU,FRI" },
    fields: [{ kind: "days", param: "days", label: "days" }],
  },
  time_range: {
    icon: Clock,
    start: { from: "08:00", to: "17:00" },
    fields: [
      { kind: "time", param: "from", label: "from" },
      { kind: "time", param: "to", label: "until" },
    ],
  },
  charging_state: {
    icon: Plug,
    start: { state: "charging" },
    fields: [{ kind: "choice", param: "state", label: "charger", options: ["charging", "discharging"] }],
  },
  program_active: { icon: AppWindowMac, start: { program: "" }, fields: [program] },
  variable: {
    icon: Variable,
    start: { name: "", op: "equals", value: "" },
    fields: [
      variableName,
      { kind: "choice", param: "op", label: "comparison", options: ["equals", "not_equals", "greater", "less"] },
      { kind: "text", param: "value", label: "value", isPrivate: true, optional: true },
    ],
  },
  open: { icon: AppWindow, start: { target: "" }, fields: [{ kind: "target", param: "target", label: "target" }] },
  arrange_windows: {
    icon: Columns2,
    start: { layout: "columns", left: "", right: "{browser}", percent: "50" },
    fields: windowFields,
  },
  close_program: { icon: SquareX, start: { program: "" }, fields: [program] },
  move_file: {
    icon: FolderInput,
    start: { file: "{trigger.path}", to: "{documents}" },
    fields: [file, destination],
  },
  copy_file: { icon: Copy, start: { file: "{trigger.path}", to: "{documents}" }, fields: [file, destination] },
  rename_file: {
    icon: FilePenLine,
    start: { file: "{trigger.path}", name: "" },
    fields: [file, { kind: "text", param: "name", label: "newName", hint: "values" }],
  },
  trash_file: { icon: Trash2, start: { file: "{trigger.path}" }, fields: [file] },
  type_text: {
    icon: TextCursorInput,
    start: { text: "" },
    fields: [{ kind: "text", param: "text", label: "typed", isPrivate: true, lines: true, hint: "values" }],
  },
  press_keys: { icon: Keyboard, start: { keys: "" }, fields: [{ kind: "keys", param: "keys", label: "pressed" }] },
  set_clipboard: {
    icon: ClipboardCopy,
    start: { text: "" },
    fields: [{ kind: "text", param: "text", label: "copied", isPrivate: true, lines: true, hint: "values" }],
  },
  set_volume: {
    icon: Volume2,
    start: { percent: "30" },
    fields: [{ kind: "number", param: "percent", label: "volume", min: 0, max: 100 }],
  },
  lock_screen: { icon: Lock, start: {}, fields: [] },
  sleep: { icon: Moon, start: {}, fields: [] },
  http_request: { icon: Globe, start: { method: "GET", url: "https://" }, fields: requestFields },
  run_command: {
    icon: SquareTerminal,
    start: { command: "" },
    fields: [{ kind: "text", param: "command", label: "command", isPrivate: true, hint: "command" }],
  },
  notify: {
    icon: Bell,
    start: { title: "", text: "" },
    fields: [
      { kind: "text", param: "title", label: "title", hint: "values" },
      { kind: "text", param: "text", label: "text", optional: true, hint: "values" },
    ],
  },
  if: { icon: Split, start: {}, fields: [] },
  delay: {
    icon: Timer,
    start: { millis: "5000" },
    fields: [{ kind: "number", param: "millis", label: "seconds", min: 0, max: 3_600_000, scale: 1000 }],
  },
  set_variable: {
    icon: Variable,
    start: { name: "", value: "" },
    fields: [variableName, { kind: "text", param: "value", label: "value", isPrivate: true, optional: true, hint: "values" }],
  },
  increment_variable: {
    icon: Plus,
    start: { name: "", by: "1" },
    fields: [variableName, { kind: "number", param: "by", label: "by", min: -1_000_000, max: 1_000_000 }],
  },
}

export function fieldsOf({ type, params = {} }: Step) {
  const fields = STEPS[type]?.fields
  return typeof fields === "function" ? fields(params) : fields
}

export const valueOf = (field: Field, params: Params = {}) =>
  params[field.param] ?? (field.kind === "choice" ? field.fallback : undefined) ?? ""

type Group = { name: keyof Text["groups"]; items: Action[] }

const group = (name: Group["name"], ...types: string[]): Group => ({
  name,
  items: types.map((type) => ({ type, params: STEPS[type]?.start })),
})

const START_CONDITION: Step = { type: "battery_level", params: { op: "below", percent: "40" } }

export const CONDITIONS = ["day_of_week", "time_range", "battery_level", "charging_state", "program_active", "variable"]

export const CATALOG: Record<Section, Group[]> = {
  triggers: [
    group("time", "time", "boot"),
    group("keyboard", "hotkey"),
    group("files", "file_added", "drive"),
    group("apps", "program"),
    group("computer", "battery_level", "charging"),
  ],
  constraints: [
    group("time", "day_of_week", "time_range"),
    group("apps", "program_active"),
    group("computer", "battery_level", "charging_state"),
    group("other", "variable"),
  ],
  actions: [
    group("apps", "open", "close_program", "arrange_windows"),
    group("files", "move_file", "copy_file", "rename_file", "trash_file"),
    group("keyboard", "type_text", "press_keys", "set_clipboard"),
    group("computer", "notify", "set_volume", "lock_screen", "sleep"),
    group("advanced", "http_request", "run_command"),
    {
      name: "flow",
      items: [{ type: "if", condition: START_CONDITION }, ...group("flow", "delay", "set_variable", "increment_variable").items],
    },
  ],
}

const isSite = (target: string) => /^https?:/.test(target)

export function stepIcon({ type, params }: Step): LucideIcon {
  if (type === "open" && isSite(params?.target ?? "")) return Globe
  return STEPS[type]?.icon ?? CircleHelp
}

/** The last part of a path or an address, without ".exe". */
const shortName = (path: string) => path.replace(/[\\/]+$/, "").split(/[\\/]/).at(-1)!.replace(/\.(exe|lnk)$/i, "")

export function placeName(path: string, text: Text) {
  return text.places[path as keyof Text["places"]] ?? shortName(path)
}

export function describeTarget(target: string) {
  if (target === "vscode://") return "VS Code"
  return isSite(target) ? target.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "") : shortName(target)
}

/** A step that this app does not know keeps its own name. */
export function describeStep(step: Action, text: Text): string {
  const describe = text.describe[step.type as keyof Text["describe"]] as ((params: Params) => string) | undefined
  if (step.type !== "if") return describe?.(step.params ?? {}) ?? text.phone[step.type] ?? step.type
  const condition = step.condition ? describeStep(step.condition, text) : ""
  return `${text.if} ${condition.replace(/^\p{Lu}(?=\p{Ll})/u, (letter) => letter.toLowerCase())}`.trim()
}

/** Only the server: the rest of an address may hold a password. */
export const describeServer = (url: string) => url.replace(/^https?:\/\//i, "").split(/[/?#]/)[0]!.split("@").at(-1)!

export const describeHotkey = (keys: string) => hotkeyNames(keys).join(" + ")

const VARIABLE = /^[A-Za-z_]\w*$/

export function isFilled(field: Field, value = "") {
  const text = value.trim()
  switch (field.kind) {
    case "text":
      return field.optional === true || text !== ""
    case "days":
      return field.optional === true || text !== ""
    case "variable":
      return VARIABLE.test(text) || (field.optional === true && text === "")
    case "url":
      return /^(https?:\/\/[^\s/]|\{)/i.test(text)
    case "target":
      return !/^(https?:\/*)?$/.test(text)
    case "number":
      return text.includes("{") || (/^-?\d+$/.test(text) && Number(text) >= field.min && Number(text) <= field.max)
    default:
      return text !== ""
  }
}

export function isComplete(step: Action): boolean {
  const { type, params, condition } = step
  if (type === "if") return condition !== undefined && isComplete(condition)
  return fieldsOf(step)?.every((field) => isFilled(field, valueOf(field, params))) ?? true
}

export function usesVariable({ triggers, constraints = [], actions }: Macro, name: string) {
  const uses = (step: Action): boolean => {
    const { params = {}, condition, then = [], otherwise = [] } = step
    return (
      fieldsOf(step)?.some(({ kind, param }) => kind === "variable" && params[param] === name) === true ||
      Object.values(params).some((value) => ["", "url:", "json:"].some((escape) => value.includes(`{${escape}${name}}`))) ||
      [...(condition ? [condition] : []), ...then, ...otherwise].some(uses)
    )
  }
  return [...triggers, ...constraints, ...actions].some(uses)
}
