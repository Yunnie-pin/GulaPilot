import type { Action, Macro, Params, Step } from "../api"

/** A step in the editor. Its key stays the same while everything else about it can change. */
export type DraftStep = {
  key: number
  type: string
  params: Params
  condition?: Step
  then: DraftStep[]
  otherwise: DraftStep[]
}

export type Draft = Omit<Macro, "triggers" | "constraints" | "actions"> & Record<Section, DraftStep[]>

export type Section = "triggers" | "constraints" | "actions"
export type Branch = "then" | "otherwise"

/** Where a new step goes: a section of the macro, or a branch of the step with that key. */
export type Place = Section | { key: number; branch: Branch }

const SECTIONS = ["triggers", "constraints", "actions"] as const

let lastKey = 0

const openStep = ({ type, params = {}, condition, then = [], otherwise = [] }: Action): DraftStep => ({
  key: ++lastKey,
  type,
  params,
  condition,
  then: then.map(openStep),
  otherwise: otherwise.map(openStep),
})

export const toAction = ({ type, params, condition, then, otherwise }: DraftStep): Action => ({
  type,
  ...(Object.keys(params).length > 0 && { params }),
  ...(condition && { condition }),
  ...(then.length > 0 && { then: then.map(toAction) }),
  ...(otherwise.length > 0 && { otherwise: otherwise.map(toAction) }),
})

export const open = (macro: Macro): Draft => ({
  ...macro,
  triggers: macro.triggers.map(openStep),
  constraints: (macro.constraints ?? []).map(openStep),
  actions: macro.actions.map(openStep),
})

export function toMacro({ constraints, ...draft }: Draft): Macro {
  return {
    ...draft,
    triggers: draft.triggers.map(toAction),
    ...(constraints.length > 0 && { constraints: constraints.map(toAction) }),
    actions: draft.actions.map(toAction),
  }
}

type EditList = (steps: DraftStep[]) => DraftStep[]

/** Applies the edit to every list, and keeps each list and step that stays the same. */
function editLists(draft: Draft, edit: EditList): Draft {
  const visit: EditList = (steps) => {
    const inside = steps.map((step) => {
      const then = visit(step.then)
      const otherwise = visit(step.otherwise)
      return then === step.then && otherwise === step.otherwise ? step : { ...step, then, otherwise }
    })
    return edit(inside.every((step, index) => step === steps[index]) ? steps : inside)
  }
  const edited = SECTIONS.map((section) => [section, visit(draft[section])] as const)
  return edited.every(([section, steps]) => steps === draft[section])
    ? draft
    : { ...draft, ...(Object.fromEntries(edited) as Record<Section, DraftStep[]>) }
}

const editStep = (draft: Draft, key: number, edit: (step: DraftStep) => DraftStep) =>
  editLists(draft, (steps) =>
    steps.some((step) => step.key === key) ? steps.map((step) => (step.key === key ? edit(step) : step)) : steps,
  )

export function allSteps(draft: Draft): DraftStep[] {
  const visit = (step: DraftStep): DraftStep[] => [step, ...[...step.then, ...step.otherwise].flatMap(visit)]
  return SECTIONS.flatMap((section) => draft[section]).flatMap(visit)
}

export const find = (draft: Draft, key: number) => allSteps(draft).find((step) => step.key === key)

export function add(draft: Draft, place: Place, action: Action) {
  const step = openStep(action)
  const added =
    typeof place === "string"
      ? { ...draft, [place]: [...draft[place], step] }
      : editStep(draft, place.key, (parent) => ({ ...parent, [place.branch]: [...parent[place.branch], step] }))
  return { draft: added, key: step.key }
}

export const remove = (draft: Draft, key: number) =>
  editLists(draft, (steps) => (steps.some((step) => step.key === key) ? steps.filter((step) => step.key !== key) : steps))

export const move = (draft: Draft, key: number, to: number) =>
  editLists(draft, (steps) => {
    const from = steps.findIndex((step) => step.key === key)
    const step = steps[from]
    if (!step || to === from || to < 0 || to >= steps.length) return steps
    return steps.toSpliced(from, 1).toSpliced(to, 0, step)
  })

export const change = (draft: Draft, key: number, params: Params) =>
  editStep(draft, key, (step) => ({ ...step, params: { ...step.params, ...params } }))

export const setCondition = (draft: Draft, key: number, condition: Step) =>
  editStep(draft, key, (step) => ({ ...step, condition }))

/** `group` names what is being typed or dragged, so that it is undone at once. */
export type History = { past: Draft[]; present: Draft; group?: string }

export function edit(history: History, next: Draft, group?: string): History {
  if (next === history.present) return history
  const continues = group !== undefined && group === history.group
  return { past: continues ? history.past : [...history.past, history.present], present: next, group }
}

export function undo(history: History): History {
  const present = history.past.at(-1)
  return present ? { past: history.past.slice(0, -1), present } : history
}
