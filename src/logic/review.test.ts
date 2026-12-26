import { expect, it } from "vitest"
import type { Action, Macro } from "../api"
import { fileName, reveal, review } from "./review"

const macro = (actions: Action[], more: Partial<Macro> = {}): Macro => ({ id: "m", name: "Uji", triggers: [], actions, ...more })
const risks = (...actions: Action[]) => review(macro(actions)).risky.map(({ type }) => type)

it("finds risky actions, also inside a branch", () => {
  const command = { type: "run_command", params: { command: "del *" } }
  expect(risks({ type: "notify" }, { type: "if", then: [{ type: "if", otherwise: [command] }] })).toEqual(["run_command"])
  expect(risks({ type: "type_text" }, { type: "press_keys" }, { type: "http_request" }, { type: "trash_file" })).toHaveLength(4)
})

it("knows which openings start something the reader cannot see", () => {
  const open = (target: string) => risks({ type: "open", params: { target } }).length === 1
  for (const target of ["https://github.com", "vscode://", "notepad", "C:\\Apps\\Zoom.exe"]) expect(open(target), target).toBe(false)
  for (const target of ["\\\\server\\x.exe", "//server/x.exe", "file://server/x.exe", "{trigger.path}", " {isi}"]) {
    expect(open(target), target).toBe(true)
  }
})

it("finds the steps that only a phone has", () => {
  const found = review(
    macro([{ type: "vibrate" }, { type: "if", condition: { type: "wifi" }, then: [{ type: "flashlight" }] }], {
      triggers: [{ type: "location" }, { type: "time" }],
      constraints: [{ type: "battery_level" }],
    }),
  )
  expect(found.triggers.map(({ type }) => type)).toEqual(["location"])
  expect(found.others.map(({ type }) => type)).toEqual(["vibrate", "wifi", "flashlight"])
})

it("does not take a trigger for an action of that name", () => {
  expect(review(macro([{ type: "time" }])).others).toHaveLength(1)
})

it("makes a file name of the name of a macro", () => {
  expect(fileName("Rapikan: PDF/unduhan?")).toBe("Rapikan PDF unduhan.json")
  expect(fileName(" ... ")).toBe("GulaPilot.json")
})

it("shows characters that hide what a command does", () => {
  expect(reveal("del \u202egpj.exe")).toBe("del \\u{202e}gpj.exe")
  expect(reveal("baris\nkedua é 😀")).toBe("baris\nkedua é 😀")
})
