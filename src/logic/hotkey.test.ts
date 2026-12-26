import { expect, it } from "vitest"
import { readHotkey, readKeys } from "./hotkey"

const press = (code: string, ...held: ("ctrlKey" | "altKey" | "shiftKey" | "metaKey")[]) =>
  readHotkey({
    code,
    ctrlKey: held.includes("ctrlKey"),
    altKey: held.includes("altKey"),
    shiftKey: held.includes("shiftKey"),
    metaKey: held.includes("metaKey"),
  })

it("writes the keys the way the engine reads them", () => {
  expect(press("KeyK", "ctrlKey", "altKey")).toBe("Ctrl+Alt+K")
  expect(press("Digit1", "shiftKey", "ctrlKey")).toBe("Ctrl+Shift+1")
  expect(press("ArrowUp", "metaKey")).toBe("Super+ArrowUp")
  expect(press("F9")).toBe("F9")
})

it("waits for a whole shortcut", () => {
  expect(press("ControlLeft", "ctrlKey")).toBeUndefined()
  expect(press("KeyK")).toBeUndefined()
  expect(press("KeyK", "shiftKey")).toBeUndefined()
})

it("takes any key to press, also one alone", () => {
  const none = { ctrlKey: false, altKey: false, shiftKey: false, metaKey: false }
  expect(readKeys({ ...none, code: "Enter" })).toBe("Enter")
  expect(readKeys({ ...none, code: "KeyC", ctrlKey: true })).toBe("Ctrl+C")
  expect(readKeys({ ...none, code: "ShiftLeft", shiftKey: true })).toBeUndefined()
})
