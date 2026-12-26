import type { Action, Language, Macro, Params, Step } from "../api"
import { askFor, isKnown, STAND_IN } from "./assistant"
import { isRisky } from "./review"
import { type Field, fieldsOf } from "./steps"

type ChangeParams = (step: Step) => Params

function mapParams(macro: Macro, change: ChangeParams): Macro {
  const visit = (step: Action): Action => {
    const { params, condition, then, otherwise } = step
    return {
      ...step,
      ...(params && { params: change(step) }),
      ...(condition && { condition: visit(condition) }),
      ...(then && { then: then.map(visit) }),
      ...(otherwise && { otherwise: otherwise.map(visit) }),
    }
  }
  const { triggers, constraints, actions } = macro
  return {
    ...macro,
    triggers: triggers.map(visit),
    ...(constraints && { constraints: constraints.map(visit) }),
    actions: actions.map(visit),
  }
}

const mapValues = (params: Params = {}, change: (value: string, param: string) => string) =>
  Object.fromEntries(Object.entries(params).map(([param, value]) => [param, change(value, param)]))

/** Addresses, paths, commands and texts that may hold a password. A value without a known field may be anything. */
function isPrivate(field: Field | undefined, value: string) {
  if (value.trim() === "" || isKnown(value)) return false
  switch (field?.kind) {
    case undefined:
    case "url":
    case "folder":
    case "file":
      return true
    case "program":
    case "target":
      return /[\\/:@]/.test(value)
    case "text":
      return field.isPrivate === true
    default:
      return false
  }
}

/** The macro as an AI may see it, with a stand-in such as PRIVATE1 for each private value, and the way back. */
export function hidePrivate({ id, name, triggers, constraints, actions }: Macro) {
  const values: string[] = []
  const standInFor = (value: string) => {
    if (!values.includes(value)) values.push(value)
    return `PRIVATE${values.indexOf(value) + 1}`
  }
  const masked = mapParams({ id, name, triggers, constraints, actions }, (step) => {
    const fields = fieldsOf(step)
    return mapValues(step.params, (value, param) =>
      isPrivate(fields?.find((field) => field.param === param), value) ? standInFor(value) : value,
    )
  })
  const restore = (answer: Macro) =>
    mapParams(answer, ({ params }) =>
      mapValues(params, (value) => value.replace(STAND_IN, (standIn, number) => values[Number(number) - 1] ?? standIn)),
    )
  return { masked, restore }
}

export function changeFor({ name, triggers, constraints, actions }: Macro, request: string, language: Language) {
  const macro = JSON.stringify({ name, triggers, constraints, actions }, null, 2)
  return askFor(
    `Change this macro:\n${macro}\n\nChange only what is asked below, and answer with the whole macro. Keep its name, its texts and all other parts exactly as they are, also stand-ins such as PRIVATE1, which hide private values, and steps that are not listed above.\n\n${request.trim()}`,
    language,
  )
}

/** The answer of the AI in the place of the macro that it changed. */
export const merge = (macro: Macro, { name, triggers, constraints, actions }: Macro): Macro => ({
  ...macro,
  name: name || macro.name,
  triggers,
  constraints,
  actions,
})

const contentsOf = ({ type, params = {}, condition }: Action): string =>
  JSON.stringify([type, Object.entries(params).filter(([, value]) => value !== "").sort(), condition ? contentsOf(condition) : ""])

const treeOf = (step: Action): string =>
  JSON.stringify([contentsOf(step), (step.then ?? []).map(treeOf), (step.otherwise ?? []).map(treeOf)])

/** Every step with those inside it, but without conditions. */
const flatten = ({ triggers, constraints = [], actions }: Macro) => {
  const visit = (step: Action): Action[] => [step, ...[...(step.then ?? []), ...(step.otherwise ?? [])].flatMap(visit)]
  return [...triggers, ...constraints, ...actions].flatMap(visit)
}

/** Tells whether a step is new or different, wherever it is now. */
export function differsFrom(before: Macro) {
  const known = new Set(flatten(before).map(contentsOf))
  return (step: Action) => !known.has(contentsOf(step))
}

/** What is different in a changed macro. Steps that only moved are not among the changed ones. */
export function compare(before: Macro, after: Macro) {
  const changed = flatten(after).filter(differsFrom(before))
  const all = ({ name, triggers, constraints = [], actions }: Macro) =>
    JSON.stringify([name, ...[triggers, constraints, actions].map((steps) => steps.map(treeOf))])
  return { isChanged: all(before) !== all(after), changed, risky: changed.filter(isRisky) }
}
