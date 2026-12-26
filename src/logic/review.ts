import type { Action, Macro, Step } from "../api"
import type { Section } from "./draft"
import { CATALOG } from "./steps"

/** They can do harm, or send something away, that the name of a macro does not tell. */
const RISKY = ["run_command", "type_text", "press_keys", "http_request", "trash_file"]

/** A file from the network, or whatever the trigger or a variable names. */
const HIDDEN_TARGET = /^\s*([\\/]{2}|file:)|\{/i

export const isRisky = ({ type, params }: Step) =>
  RISKY.includes(type) || (type === "open" && HIDDEN_TARGET.test(params?.target ?? ""))

export const isAvailable = (section: Section, { type }: Step) =>
  CATALOG[section].some(({ items }) => items.some((item) => item.type === type))

/** What to know about a macro from someone else before it is saved. */
export function review({ triggers, constraints = [], actions }: Macro) {
  const flatten = (action: Action): Action[] => [action, ...[...(action.then ?? []), ...(action.otherwise ?? [])].flatMap(flatten)]
  const all = actions.flatMap(flatten)
  const missing = (section: Section, steps: Step[]) => steps.filter((step) => !isAvailable(section, step))
  return {
    risky: all.filter(isRisky),
    triggers: missing("triggers", triggers),
    others: [
      ...missing("constraints", constraints),
      ...all.flatMap(({ condition, ...action }) => [
        ...missing("actions", [action]),
        ...missing("constraints", condition ? [condition] : []),
      ]),
    ],
  }
}

export function fileName(name: string) {
  const safe = name.replace(/[\\/:*?"<>|\p{Cc}]+/gu, " ").replace(/\s+/g, " ").replace(/^[ .]+|[ .]+$/g, "")
  return `${safe || "GulaPilot"}.json`
}

/** Invisible characters, some of which turn the text around them, become readable. */
export const reveal = (text: string) =>
  text.replace(/[\p{Cf}\p{Cc}]/gu, (sign) => (/[\n\t\u200d]/.test(sign) ? sign : `\\u{${sign.codePointAt(0)!.toString(16)}}`))
