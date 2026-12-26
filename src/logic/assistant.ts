import type { Action, Language, Macro, Params, Step } from "../api"
import prompt from "./assistant-prompt.txt?raw"
import { type Field, fieldsOf, isComplete, isFilled, STEPS, valueOf } from "./steps"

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
export const isKnown = (value: string) => /^\{[\w.]+\}$/.test(value)

/** Whether the engine would refuse this value. */
function isWrong(field: Field, value: string) {
  switch (field.kind) {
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
      return value !== "" && !isFilled(field, value)
  }
}

const GUESSED: Field["kind"][] = ["program", "folder", "file", "target", "url"]

const isGuess = (field: Field, value: string) =>
  isWrong(field, value) || field.param === "command" || (GUESSED.includes(field.kind) && !isKnown(value))

/** Whether the AI had to guess something in this step, or wrote what the engine would refuse. */
export function needsCheck(step: Action): boolean {
  if (step.type === "if") return !step.condition || needsCheck(step.condition)
  const params: Params = step.params ?? {}
  return !Object.hasOwn(STEPS, step.type) || !isComplete(step) || fieldsOf(step)!.some((field) => isGuess(field, valueOf(field, params).trim()))
}

/** Takes the place of a private value in a macro that an AI is asked to change. */
export const STAND_IN = /PRIVATE(\d{1,4})/g

const partsOf = ({ condition, then = [], otherwise = [] }: Action) => [...(condition ? [condition] : []), ...then, ...otherwise]
const stepsOf = ({ triggers, constraints = [], actions }: Macro): Action[] => [...triggers, ...constraints, ...actions]

const typesIn = (steps: Action[]): string[] => steps.flatMap((step) => [step.type, ...typesIn(partsOf(step))])

/** What the engine would refuse in this step and those inside it, in English for the AI. */
function mistakesIn(step: Action, kept: string[]): string[] {
  const { type, params } = step
  const inside = partsOf(step).flatMap((part) => mistakesIn(part, kept))
  if (kept.includes(type)) return inside
  if (!Object.hasOwn(STEPS, type)) return [`the type "${type}" does not exist`, ...inside]
  const wrong = (fieldsOf(step) ?? []).filter((field) => {
    const value = valueOf(field, params).trim()
    return value.search(STAND_IN) < 0 && isWrong(field, value)
  })
  return [...wrong.map((field) => `"${field.param}" of ${type} cannot be "${valueOf(field, params)}"`), ...inside]
}

/**
 * Lets a connected AI write a macro, or change `old`, which may hold steps that this app does not know. Each question costs the user money, so it gets
 * only one chance to correct itself.
 */
export async function writeMacro(question: string, ask: (question: string) => Promise<string>, old?: Macro): Promise<Macro | undefined> {
  const kept = old ? typesIn(stepsOf(old)).filter((type) => !Object.hasOwn(STEPS, type)) : []
  const answer = await ask(question)
  const macro = readAnswer(answer)
  const mistakes = macro
    ? stepsOf(macro).flatMap((step) => mistakesIn(step, kept))
    : ["it holds no JSON object of a macro with triggers and actions"]
  if (mistakes.length === 0) return macro
  const correcting = ask(`${question}\n\nAn earlier answer was rejected because ${mistakes.join("; ")}. Correct it:\n${answer}`)
  const corrected = correcting.then(readAnswer)
  return (await (macro ? corrected.catch(() => undefined) : corrected)) ?? macro
}
