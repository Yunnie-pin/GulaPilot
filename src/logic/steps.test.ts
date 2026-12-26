import { describe, expect, it } from "vitest"
import { TEXTS } from "../text"
import { CATALOG, describeStep, fieldsOf, isComplete, STEPS, usesVariable } from "./steps"

const id = TEXTS.id
const en = TEXTS.en

describe("steps", () => {
  it("names every step on offer in both languages", () => {
    for (const { items } of Object.values(CATALOG).flat()) {
      for (const { type } of items) {
        expect(STEPS[type], type).toBeDefined()
        expect(id.steps[type as keyof typeof id.steps], type).toBeTruthy()
        expect(en.steps[type as keyof typeof en.steps], type).toBeTruthy()
      }
    }
  })

  it.each([
    [{ type: "hotkey", params: { keys: "Ctrl+Alt+K" } }, "Ctrl + Alt + K", "Ctrl + Alt + K"],
    [{ type: "file_added", params: { folder: "{downloads}", pattern: "*.pdf" } }, "*.pdf baru di Downloads", "New *.pdf in Downloads"],
    [{ type: "file_added", params: { folder: "C:\\Data\\Foto" } }, "File baru di Foto", "New file in Foto"],
    [{ type: "day_of_week", params: { days: "MON,TUE,WED,THU,FRI" } }, "Senin–Jumat", "Monday–Friday"],
    [{ type: "day_of_week", params: { days: "SAT,SUN" } }, "Sab, Min", "Sat, Sun"],
    [{ type: "time_range", params: { from: "08:00", to: "17:00" } }, "08.00–17.00", "08:00–17:00"],
    [{ type: "open", params: { target: "https://github.com/" } }, "Buka github.com", "Open github.com"],
    [{ type: "open", params: { target: "C:\\Apps\\Zoom.exe" } }, "Buka Zoom", "Open Zoom"],
    [{ type: "delay", params: { millis: "1500" } }, "Tunggu 1,5 detik", "Wait 1.5 seconds"],
    [{ type: "time", params: { time: "08:00", days: "MON,TUE,WED,THU,FRI" } }, "Pukul 08.00, Senin–Jumat", "At 08:00, Monday–Friday"],
    [{ type: "time", params: { time: "08:00" } }, "Pukul 08.00", "At 08:00"],
    [{ type: "program", params: { program: "Zoom.exe", state: "closed" } }, "Zoom ditutup", "Zoom closes"],
    [{ type: "arrange_windows", params: { left: "Code.exe", layout: "full" } }, "Penuhkan VS Code", "Fill the screen with VS Code"],
    [{ type: "press_keys", params: { keys: "Ctrl+C" } }, "Tekan Ctrl + C", "Press Ctrl + C"],
    [{ type: "run_command", params: { command: "del /q *.tmp" } }, "Jalankan: del /q *.tmp", "Run: del /q *.tmp"],
    [
      { type: "http_request", params: { method: "POST", url: "https://user:sandi@api.id/kirim?token=1" } },
      "Kirim ke api.id",
      "Send to api.id",
    ],
    [{ type: "location", params: {} }, "Lokasi", "Location"],
    [{ type: "dari_masa_depan", params: {} }, "dari_masa_depan", "dari_masa_depan"],
    [
      { type: "if", condition: { type: "battery_level", params: { op: "below", percent: "40" } } },
      "Jika baterai di bawah 40%",
      "If battery below 40%",
    ],
  ])("describes %j", (step, indonesian, english) => {
    expect(describeStep(step, id)).toBe(indonesian)
    expect(describeStep(step, en)).toBe(english)
  })

  it.each([
    [{ type: "open", params: { target: " " } }, false],
    [{ type: "open", params: { target: "https://" } }, false],
    [{ type: "open", params: { target: "notepad" } }, true],
    [{ type: "battery_level", params: { op: "below", percent: "120" } }, false],
    [{ type: "battery_level", params: { op: "below", percent: "{batas}" } }, true],
    [{ type: "set_variable", params: { name: "2x" } }, false],
    [{ type: "set_variable", params: { name: "jumlah_2" } }, true],
    [{ type: "day_of_week", params: { days: "" } }, false],
    [{ type: "file_added", params: { folder: "{downloads}" } }, true],
    [{ type: "if", condition: { type: "variable", params: { op: "equals" } } }, false],
    [{ type: "if" }, false],
    [{ type: "location" }, true],
    [{ type: "time", params: { time: "08:00" } }, true],
    [{ type: "http_request", params: { method: "GET", url: "api.id" } }, false],
    [{ type: "http_request", params: { method: "GET", url: "https://api.id" } }, true],
    [{ type: "http_request", params: { method: "GET", url: "https://api.id", save_to: "2x" } }, false],
    [{ type: "arrange_windows", params: { left: "Code.exe", right: "", percent: "50" } }, false],
    [{ type: "arrange_windows", params: { left: "Code.exe", layout: "full" } }, true],
  ])("knows whether %j is complete", (step, complete) => {
    expect(isComplete(step)).toBe(complete)
  })

  it("asks only for what the choice needs", () => {
    const params = (type: string, chosen: Record<string, string>) => fieldsOf({ type, params: chosen })?.map(({ param }) => param)
    expect(params("arrange_windows", { layout: "full" })).toEqual(["layout", "left"])
    expect(params("arrange_windows", {})).toEqual(["layout", "left", "right", "percent"])
    expect(params("http_request", { method: "GET" })).not.toContain("body")
    expect(params("http_request", { method: "POST" })).toContain("body")
  })

  it("finds the macros that use a variable, also inside a branch", () => {
    const action = { type: "if", then: [{ type: "notify", params: { title: "Sudah {jumlah}" } }] }
    const macro = { id: "m", name: "", triggers: [], actions: [action] }
    expect(usesVariable(macro, "jumlah")).toBe(true)
    expect(usesVariable(macro, "jum")).toBe(false)
    expect(usesVariable({ ...macro, actions: [{ type: "set_variable", params: { name: "jum" } }] }, "jum")).toBe(true)
    expect(usesVariable({ ...macro, actions: [{ type: "http_request", params: { save_to: "jawaban" } }] }, "jawaban")).toBe(true)
    expect(usesVariable({ ...macro, actions: [{ type: "http_request", params: { url: "https://a.id/{url:kota}" } }] }, "kota")).toBe(true)
  })
})
