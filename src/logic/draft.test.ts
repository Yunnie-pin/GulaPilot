import { describe, expect, it } from "vitest"
import type { Macro } from "../api"
import { add, change, edit, find, move, open, remove, setCondition, toMacro, undo } from "./draft"

const macro: Macro = {
  id: "m",
  name: "Contoh",
  tags: ["kerja"],
  triggers: [{ type: "hotkey", params: { keys: "Ctrl+Alt+K" } }],
  constraints: [{ type: "day_of_week", params: { days: "MON" } }],
  actions: [
    { type: "open", params: { target: "https://github.com" } },
    {
      type: "if",
      condition: { type: "battery_level", params: { op: "below", percent: "40" } },
      then: [{ type: "notify", params: { title: "a" } }, { type: "notify", params: { title: "b" } }],
    },
  ],
}

const types = (steps: { type: string }[]) => steps.map((step) => step.type)

describe("draft", () => {
  it("gives back the macro it was opened with", () => {
    expect(toMacro(open(macro))).toEqual(macro)
  })

  it("adds a step to a list and to a branch", () => {
    let draft = open(macro)
    const branch = draft.actions[1]!
    draft = add(draft, "actions", { type: "delay", params: { millis: "1000" } }).draft
    const added = add(draft, { key: branch.key, branch: "otherwise" }, { type: "notify" })
    const saved = toMacro(added.draft)
    expect(types(saved.actions)).toEqual(["open", "if", "delay"])
    expect(types(saved.actions[1]!.otherwise!)).toEqual(["notify"])
    expect(find(added.draft, added.key)?.type).toBe("notify")
  })

  it("moves a step within its own list only", () => {
    const draft = open(macro)
    const [first, second] = draft.actions[1]!.then
    const moved = toMacro(move(draft, second!.key, 0))
    expect(moved.actions[1]!.then!.map((step) => step.params?.title)).toEqual(["b", "a"])
    expect(move(draft, first!.key, -1)).toBe(draft)
    expect(move(draft, first!.key, 2)).toBe(draft)
  })

  it("changes and removes a step inside a branch", () => {
    const draft = open(macro)
    const [first, second] = draft.actions[1]!.then
    const changed = remove(change(draft, first!.key, { title: "c" }), second!.key)
    expect(toMacro(changed).actions[1]!.then).toEqual([{ type: "notify", params: { title: "c" } }])
  })

  it("replaces the condition of a branch", () => {
    const draft = open(macro)
    const condition = { type: "charging_state", params: { state: "charging" } }
    expect(toMacro(setCondition(draft, draft.actions[1]!.key, condition)).actions[1]!.condition).toEqual(condition)
  })
})

describe("undo", () => {
  const start = { past: [], present: open(macro) }

  it("returns to exactly the saved draft", () => {
    const edited = edit(edit(start, { ...start.present, name: "a" }), { ...start.present, name: "b" })
    expect(undo(undo(edited)).present).toBe(start.present)
    expect(undo(start)).toBe(start)
  })

  it("takes typing in one field back at once", () => {
    const typed = edit(edit(start, { ...start.present, name: "a" }, "name"), { ...start.present, name: "ab" }, "name")
    expect(undo(typed).present).toBe(start.present)
  })

  it("adds nothing when nothing changed", () => {
    expect(edit(start, start.present)).toBe(start)
  })
})
