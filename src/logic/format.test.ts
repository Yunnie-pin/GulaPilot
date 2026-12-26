import { expect, it } from "vitest"
import { formatDuration, formatWhen } from "./format"

const now = new Date(2026, 11, 26, 22, 0)
const at = (day: number, hours: number, minutes: number) => new Date(2026, 11, day, hours, minutes).getTime()

it("names today and yesterday", () => {
  expect(formatWhen(at(26, 10, 42), "id", now)).toBe("10.42")
  expect(formatWhen(at(25, 21, 15), "id", now)).toBe("Kemarin 21.15")
  expect(formatWhen(at(25, 21, 15), "en", now)).toBe("Yesterday 21:15")
  expect(formatWhen(at(20, 9, 5), "id", now)).toBe("20 Des 09.05")
})

it("shows how long a run took", () => {
  expect(formatDuration(2400, "id")).toBe("2,4 dtk")
  expect(formatDuration(2400, "en")).toBe("2.4 secs")
})
