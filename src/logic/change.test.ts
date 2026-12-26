import { describe, expect, it, vi } from "vitest"
import type { Action, Macro } from "../api"
import { readAnswer, writeMacro } from "./assistant"
import { changeFor, compare, hidePrivate, merge } from "./change"

const step = (type: string, params: Action["params"] = {}): Action => ({ type, params })

const secrets: Action[] = [
  step("open", { target: "https://secret.example/a" }),
  step("open", { target: "C:\\Users\\secret\\a.exe" }),
  step("close_program", { program: "C:\\secret\\a.exe" }),
  step("move_file", { file: "{trigger.path}", to: "{documents}\\secret" }),
  step("type_text", { text: "secret password" }),
  step("set_clipboard", { text: "secret" }),
  step("set_variable", { name: "token", value: "secret" }),
  step("run_command", { command: "net use /user:secret" }),
  step("http_request", { method: "POST", url: "https://a.example/secret", headers: "X-Key: secret", body: '{"a":"secret"}' }),
  step("http_request", { method: "GET", url: "https://a.example", body: "secret, left from a POST" }),
  step("vibrate", { place: "secret" }),
]
const macro: Macro = {
  id: "m1",
  name: "Work",
  enabled: true,
  triggers: [step("file_added", { folder: "D:\\secret", pattern: "*.pdf" })],
  constraints: [step("variable", { name: "mode", op: "equals", value: "secret" })],
  actions: [
    { ...step("if"), condition: step("program_active", { program: "Code.exe" }), then: secrets, otherwise: [step("notify", { title: "Done" })] },
    step("open", { target: "Spotify.exe" }),
    step("set_clipboard", { text: "{trigger.name}" }),
  ],
  category: "secret",
  tags: ["secret"],
  workspace: "secret",
}

describe("what an AI sees of a macro", () => {
  const { masked, restore } = hidePrivate(macro)
  const question = changeFor(masked, "Use {language} at 7", "en")

  it("holds nothing private", () => {
    expect(question).not.toContain("secret")
    expect(question).not.toContain("m1")
  })

  it("still holds what it needs to understand the macro", () => {
    for (const part of ["Work", "*.pdf", "Code.exe", "Spotify.exe", "{trigger.path}", "{trigger.name}", "POST", "Done", "token"]) {
      expect(question).toContain(part)
    }
    expect(question.trim().endsWith("Use {language} at 7")).toBe(true)
  })

  it("gives the same macro back when nothing changes", () => {
    const answer = restore(readAnswer(JSON.stringify(masked))!)
    expect(answer.triggers).toEqual(macro.triggers)
    expect(answer.constraints).toEqual(macro.constraints)
    expect(compare(macro, answer)).toEqual({ isChanged: false, changed: [], risky: [] })
  })

  it("tells many values apart and leaves unknown ones", () => {
    const many = { ...macro, actions: Array.from({ length: 12 }, (_, index) => step("type_text", { text: `text ${index}` })) }
    const hidden = hidePrivate(many)
    expect(hidden.restore(hidden.masked).actions).toEqual(many.actions)
    expect(hidden.restore({ ...many, actions: [step("open", { target: "PRIVATE99" })] }).actions[0]!.params).toEqual({ target: "PRIVATE99" })
  })

  it("may put a value inside another one", () => {
    const [stand] = Object.values(hidePrivate({ ...macro, triggers: [step("file_added", { folder: "D:\\a$&b" })] }).masked.triggers[0]!.params!)
    const { restore } = hidePrivate({ ...macro, triggers: [step("file_added", { folder: "D:\\a$&b" })] })
    expect(restore({ ...macro, actions: [step("move_file", { to: `${stand}\\Old` })] }).actions[0]!.params).toEqual({ to: "D:\\a$&b\\Old" })
  })
})

describe("the changed macro", () => {
  it("stays the same macro", () => {
    const answer = readAnswer(JSON.stringify({ name: "", triggers: [step("boot")], actions: [step("sleep")] }))!
    expect(merge(macro, answer)).toMatchObject({ id: "m1", name: "Work", enabled: true, workspace: "secret", triggers: [{ type: "boot" }] })
  })

  it("tells which steps are new or different, wherever they went", () => {
    const small = { ...macro, constraints: [], actions: [step("sleep"), step("notify", { title: "a", text: "" })] }
    const changed = { ...small, actions: [step("notify", { title: "a" }), step("notify", { title: "b" }), step("run_command", { command: "dir" })] }
    const found = compare(small, changed)
    expect(found.isChanged).toBe(true)
    expect(found.changed.map(({ params }) => params)).toEqual([{ title: "b" }, { command: "dir" }])
    expect(found.risky.map(({ type }) => type)).toEqual(["run_command"])
  })

  it("is changed when a step only moved or went away", () => {
    const small = { ...macro, actions: [step("sleep"), step("lock_screen")] }
    for (const actions of [[step("lock_screen"), step("sleep")], [step("sleep")]]) {
      expect(compare(small, { ...small, actions })).toEqual({ isChanged: true, changed: [], risky: [] })
    }
  })
})

describe("a connected AI", () => {
  it("is not corrected about hidden values or steps that were there before", async () => {
    const { masked } = hidePrivate(macro)
    const ask = vi.fn(async (_: string) => JSON.stringify(masked))
    await writeMacro(changeFor(masked, "x", "en"), ask, macro)
    expect(ask).toHaveBeenCalledTimes(1)
  })

  it("never gets a private value in a correction", async () => {
    const { masked } = hidePrivate(macro)
    const ask = vi.fn(async (_: string) => JSON.stringify({ ...masked, actions: [...masked.actions, step("dance")] }))
    await writeMacro(changeFor(masked, "x", "en"), ask, macro)
    expect(ask).toHaveBeenCalledTimes(2)
    expect(ask.mock.calls[1]![0]).toContain('"dance"')
    expect(ask.mock.calls[1]![0]).not.toContain("secret")
  })
})
