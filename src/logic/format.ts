import type { Language } from "../api"

const LOCALES = { id: "id-ID", en: "en-GB" } as const

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)

const startOfDay = (date: Date) => new Date(date.getFullYear(), date.getMonth(), date.getDate())

export function formatWhen(at: number, language: Language, now = new Date()) {
  const locale = LOCALES[language]
  const date = new Date(at)
  const time = date.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })
  const days = Math.round((startOfDay(now).getTime() - startOfDay(date).getTime()) / 86_400_000)
  if (days === 0) return time
  if (days === 1) return `${capitalize(new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(-1, "day"))} ${time}`
  return `${date.toLocaleDateString(locale, { day: "numeric", month: "short" })} ${time}`
}

export const formatDuration = (millis: number, language: Language) =>
  new Intl.NumberFormat(LOCALES[language], { style: "unit", unit: "second", maximumFractionDigits: 1 }).format(millis / 1000)

export const formatNumber = (value: number, language: Language) =>
  new Intl.NumberFormat(LOCALES[language], { maximumFractionDigits: 3 }).format(value)

export const formatTime = (time: string, language: Language) => (language === "id" ? time.replace(":", ".") : time)
