import { CircleCheck, CircleX, Minus, Octagon, Play } from "lucide-react"
import type { Entry, Progress } from "../api"
import type { Text } from "../text"

export const RESULT_ICONS = {
  completed: CircleCheck,
  failed: CircleX,
  skipped: Minus,
  busy: Minus,
  stopped: Octagon,
  running: Play,
} satisfies Record<Progress["state"], unknown>

export function describeReason(result: Progress, text: Text) {
  if (result.state === "failed") return result.reason
  if (result.state === "busy") return text.history.busy
  if (result.state === "skipped") return text.history.skipped[result.condition] ?? text.history.otherSkip
  return undefined
}

export function describeTrigger({ trigger, detail }: Entry, text: Text) {
  if (!trigger) return text.history.manual
  const name = text.steps[trigger as keyof Text["steps"]] ?? trigger
  if (!detail) return name
  return `${name}: ${detail}${trigger === "battery_level" ? "%" : ""}`
}
