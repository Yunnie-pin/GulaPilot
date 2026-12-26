import { describe, expect, it, vi } from "vitest"
import type { Action } from "../api"
import { askFor, needsCheck, readAnswer, writeMacro } from "./assistant"
import { CATALOG, fieldsOf, isComplete, STEPS } from "./steps"

const macro = {
  name: "Tidy",
  triggers: [{ type: "file_added", params: { folder: "{downloads}", pattern: "*.pdf" } }],
  actions: [{ type: "move_file", params: { file: "{trigger.path}", to: "{documents}" } }],
}
const step = (type: string, params: Action["params"] = {}): Action => ({ type, params })

describe("the request", () => {
  const request = askFor("Move {language} files", "en")

  it("holds what the user wrote and the language of the texts", () => {
    expect(request.trim().endsWith("Move {language} files")).toBe(true)
    expect(request).toContain("in English")
    expect(askFor("x", "id")).toContain("in Indonesian")
  })

  it("explains every step on offer with all its fields", () => {
    for (const [section, title] of [["triggers", "Triggers:"], ["constraints", "Conditions,"], ["actions", "Actions:"]] as const) {
      const lines = request.split(`\n${title}`)[1]!.split("\n\n")[0]!.split("\n")
      for (const { type } of CATALOG[section].flatMap(({ items }) => items)) {
        const line = lines.find((line) => line.startsWith(`- ${type}:`))
        expect(line, type).toBeDefined()
        const params = [STEPS[type]?.start, { method: "POST" }].flatMap((params) => fieldsOf({ type, params }) ?? [])
        for (const { param } of params) expect(line, type).toContain(param)
      }
    }
  })

  it("shows an example that this app can read", () => {
    const example = readAnswer(request.split("Rules:")[0]!)
    expect(example?.triggers.length).toBeGreaterThan(0)
    expect([...example!.triggers, ...example!.constraints!, ...example!.actions].every(isComplete)).toBe(true)
  })
})

describe("the answer", () => {
  it("is found between other text", () => {
    const json = JSON.stringify(macro, null, 2)
    for (const answer of [json, `Sure! It uses {trigger.path}.\n\`\`\`json\n${json}\n\`\`\`\nReplace {documents} if you like.`, `Here: ${json}`]) {
      expect(readAnswer(answer), answer).toMatchObject(macro)
    }
  })

  it("comes in turned off, as a new macro without anything else", () => {
    const read = readAnswer(JSON.stringify({ ...macro, id: "a", enabled: true, workspace: "w" }))
    expect(read?.enabled).toBe(false)
    expect(read?.id).not.toBe("a")
    expect(read).not.toHaveProperty("workspace")
  })

  it("may be an exported file", () => {
    expect(readAnswer(JSON.stringify({ format: 1, macros: [macro] }))).toMatchObject(macro)
  })

  it("may hold numbers where the engine wants text", () => {
    const low = { name: "Low", triggers: [step("battery_level")], actions: [{ type: "notify", params: { title: 20, text: null } }] }
    expect(readAnswer(JSON.stringify(low))?.actions[0]?.params).toEqual({ title: "20" })
  })

  it("keeps the branches of a decision", () => {
    const actions = [{ type: "if", condition: step("battery_level", { op: "below", percent: "40" }), then: [step("sleep")], otherwise: [] }]
    expect(readAnswer(JSON.stringify({ ...macro, actions }))?.actions[0]).toMatchObject({ type: "if", then: [{ type: "sleep" }] })
  })

  it("is refused when it holds no usable macro", () => {
    const broken = [{ ...macro, actions: [] }, { ...macro, triggers: "time" }, { ...macro, actions: [{ params: {} }] }, { ...macro, actions: [{ type: "if", then: [1] }] }]
    for (const answer of ["", "I cannot do that.", "{ not json }", "[]", ...broken.map((one) => JSON.stringify(one))]) {
      expect(readAnswer(answer), answer).toBeUndefined()
    }
  })
})

describe("what to check", () => {
  it("is anything the AI cannot know", () => {
    const guesses = [
      step("open", { target: "https://example.com" }),
      step("close_program", { program: "Spotify.exe" }),
      step("move_file", { file: "{trigger.path}", to: "D:\\Study" }),
      step("http_request", { method: "GET", url: "https://example.com/webhook" }),
      step("run_command", { command: "dir" }),
      { type: "if", condition: step("program_active", { program: "Code.exe" }) },
    ]
    for (const guess of guesses) expect(needsCheck(guess), guess.type).toBe(true)
  })

  it("leaves out what is certain", () => {
    for (const certain of [...macro.triggers, ...macro.actions, step("set_volume", { percent: "0" }), step("hotkey", { keys: "Ctrl+Alt+ArrowUp" })]) {
      expect(needsCheck(certain), certain.type).toBe(false)
    }
  })

  it("includes values that the engine would refuse", () => {
    const wrong = [
      step("set_volume", { percent: "30%" }),
      step("charging", { state: "plugged" }),
      step("time", { time: "7 am" }),
      step("day_of_week", { days: "Monday" }),
      step("hotkey", { keys: "Ctrl+Alt+Up" }),
      step("press_keys", { keys: "Control+C" }),
      step("vibrate"),
    ]
    for (const one of wrong) expect(needsCheck(one), one.type).toBe(true)
  })
})

describe("a connected AI", () => {
  const good = JSON.stringify(macro)
  const loud = { ...macro, actions: [{ type: "if", condition: step("battery_level", { op: "low", percent: "5" }), then: [step("set_volume", { percent: "200" }), step("vibrate")] }] }
  const answers = (...given: (string | Error)[]) => {
    const ask = vi.fn<(question: string) => Promise<string>>()
    for (const one of given) one instanceof Error ? ask.mockRejectedValueOnce(one) : ask.mockResolvedValueOnce(one)
    return ask
  }

  it("is asked once when its answer can be used", async () => {
    const ask = answers(good)
    expect(await writeMacro("Tidy up", ask)).toMatchObject(macro)
    expect(ask.mock.calls).toEqual([["Tidy up"]])
  })

  it("may leave guesses and gaps for the user", async () => {
    const ask = answers(JSON.stringify({ ...macro, actions: [step("open", { target: "" }), step("run_command", { command: "dir" })] }))
    await writeMacro("Tidy up", ask)
    expect(ask).toHaveBeenCalledTimes(1)
  })

  it("hears once what is wrong with its answer", async () => {
    const ask = answers(JSON.stringify(loud), good)
    expect(await writeMacro("Tidy up", ask)).toMatchObject(macro)
    const again = ask.mock.calls[1]![0]
    for (const part of ["Tidy up", '"vibrate"', '"200"', '"low"', JSON.stringify(loud)]) expect(again).toContain(part)
  })

  it("is never asked a third time", async () => {
    const ask = answers("No.", "Still no.")
    expect(await writeMacro("Tidy up", ask)).toBeUndefined()
    expect(ask).toHaveBeenCalledTimes(2)
  })

  it("still helps when only its correction fails", async () => {
    for (const second of ["No.", new Error("offline")]) {
      expect(await writeMacro("Tidy up", answers(JSON.stringify(loud), second))).toMatchObject({ name: "Tidy" })
    }
    await expect(writeMacro("Tidy up", answers("No.", new Error("offline")))).rejects.toThrow("offline")
  })
})
