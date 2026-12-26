import type { Action, Language, Macro, Params, Step } from "../api"
import prompt from "./assistant-prompt.txt?raw"
import { type Field, fieldsOf, isComplete, STEPS, valueOf } from "./steps"

const LANGUAGES: Record<Language, string> = { en: "English", id: "Indonesian" }

/** What the user wants goes in last, so that braces in it are never taken for a placeholder. */
export const askFor = (request: string, language: Language) =>
  prompt.replace("{language}", LANGUAGES[language]).replace("{request}", () => request.trim())

type Json = Record<string, unknown>

const isObject = (value: unknown): value is Json => typeof value === "object" && value !== null && !Array.isArray(value)

function parse(text: string): unknown {
  try {
    return JSON.parse(text)
  } catch {
    return undefined
  }
}

/** A list in which every item can be read; a missing list is empty. */
function readList<Item>(list: unknown = [], read: (item: unknown) => Item | undefined): Item[] | undefined {
  if (!Array.isArray(list)) return undefined
  const items = list.map(read)
  return items.every((item) => item !== undefined) ? items : undefined
}

function readStep(value: unknown): Step | undefined {
  if (!isObject(value) || typeof value.type !== "string") return undefined
  const params = Object.entries(isObject(value.params) ? value.params : {}).filter(([, param]) => param !== null)
  const asText = (param: unknown) => (typeof param === "object" ? JSON.stringify(param) : String(param))
  return { type: value.type, params: Object.fromEntries(params.map(([name, param]) => [name, asText(param)])) }
}

function readAction(value: unknown): Action | undefined {
  const step = readStep(value)
  if (!step || !isObject(value) || step.type !== "if") return step
  const condition = readStep(value.condition)
  const then = readList(value.then, readAction)
  const otherwise = readList(value.otherwise, readAction)
  return condition && then && otherwise && { ...step, condition, then, otherwise }
}

function readMacro(value: unknown): Macro | undefined {
  if (!isObject(value)) return undefined
  if (Array.isArray(value.macros)) return readMacro(value.macros[0])
  const triggers = readList(value.triggers, readStep)
  const constraints = readList(value.constraints, readStep)
  const actions = readList(value.actions, readAction)
  if (!triggers || !constraints || !actions?.length) return undefined
  const name = typeof value.name === "string" ? value.name.trim().slice(0, 60) : ""
  return { id: crypto.randomUUID(), name, enabled: false, triggers, constraints, actions }
}

/** The macro in the answer of an AI, new and turned off, whatever is written around it. */
export function readAnswer(answer: string): Macro | undefined {
  const blocks = [...answer.matchAll(/```\w*\s([\s\S]*?)```/g)].map(([, block]) => block!)
  const whole = answer.slice(answer.search(/\{\s*"/), answer.lastIndexOf("}") + 1)
  for (const text of [...blocks, whole]) {
    const macro = readMacro(parse(text))
    if (macro) return macro
  }
  return undefined
}

const TIME = /^([01]?\d|2[0-3]):[0-5]\d$/
const DAYS = /^(MON|TUE|WED|THU|FRI|SAT|SUN)(\s*,\s*(MON|TUE|WED|THU|FRI|SAT|SUN))*$/i
const KEYS =
  /^((Ctrl|Alt|Shift|Super)\+)*([A-Z\d]|F([1-9]|1\d|2[0-4])|Numpad\w+|Media\w+|Arrow(Up|Down|Left|Right)|Page(Up|Down)|Enter|Tab|Space|Backspace|Delete|Insert|Escape|Home|End|PrintScreen|Minus|Equal|Comma|Period|Semicolon|Slash|Backquote|BracketLeft|BracketRight|Backslash|Quote)$/

/** A place or a value that GulaPilot fills in itself. */
const isKnown = (value: string) => /^\{[\w.]+\}$/.test(value)

function isGuess(field: Field, value: string) {
  switch (field.kind) {
    case "program":
    case "folder":
    case "file":
    case "target":
    case "url":
      return !isKnown(value)
    case "choice":
      return !field.options.some((option) => option === value)
    case "time":
      return !TIME.test(value)
    case "days":
      return value !== "" && !DAYS.test(value)
    case "hotkey":
    case "keys":
      return !KEYS.test(value)
    default:
      return field.param === "command"
  }
}

/** Whether the AI had to guess something in this step, or wrote what the engine would refuse. */
export function needsCheck(step: Action): boolean {
  if (step.type === "if") return !step.condition || needsCheck(step.condition)
  const params: Params = step.params ?? {}
  return !Object.hasOwn(STEPS, step.type) || !isComplete(step) || fieldsOf(step)!.some((field) => isGuess(field, valueOf(field, params).trim()))
}
