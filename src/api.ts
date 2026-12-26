import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { useEffect, useState } from "react"

export type Params = Record<string, string>

/** A trigger or a condition. */
export type Step = { type: string; params?: Params }

export type Action = Step & { condition?: Step; then?: Action[]; otherwise?: Action[] }

export type Macro = {
  id: string
  name: string
  enabled?: boolean
  triggers: Step[]
  constraints?: Step[]
  actions: Action[]
  category?: string
  tags?: string[]
  workspace?: string
}

export type Progress =
  | { state: "running" | "completed" | "busy" | "stopped" }
  | { state: "skipped"; condition: string }
  | { state: "failed"; action: string; reason: string }

export type Entry = {
  at: number
  id: string
  name: string
  trigger: string | null
  detail: string | null
  millis: number
  result: Progress
}

export type MacroView = { macro: Macro; enabled: boolean; last: Entry | null; problem: string | null }

export type Language = "id" | "en"
export type Theme = "system" | "light" | "dark"

export type Settings = {
  language: Language
  theme: Theme
  pause_in_full_screen: boolean
  notify_failures: boolean
}

export type SettingsView = Settings & { starts_with_windows: boolean; emergency_problem: string | null }

/** `custom` is any server that understands the format of OpenAI. */
export type AiService = "claude" | "openai" | "gemini" | "deepseek" | "openrouter" | "custom"
type AiAddress = { provider: AiService; address: string; model: string }
export type AiView = AiAddress & { has_key: boolean }
/** An empty key means the saved one. */
export type AiDraft = AiAddress & { key: string }

type Queries = {
  macros: MacroView[]
  examples: Macro[]
  latest: Record<string, Progress>
  history: Entry[]
  variables: Params
  load_settings: SettingsView
  programs: string[]
  ai_connection: AiView | null
}

export const load = <Name extends keyof Queries>(name: Name) => invoke<Queries[Name]>(name)

export const saveMacro = (content: Macro) => invoke<void>("save_macro", { content })
export const deleteMacro = (id: string) => invoke<void>("delete_macro", { id })
export const setEnabled = (id: string, enabled: boolean) => invoke<void>("set_enabled", { id, enabled })
export const run = (content: Macro) => invoke<void>("run", { content })
export const stop = () => invoke<void>("stop")
export const clearHistory = () => invoke<void>("clear_history")
export const setVariable = (name: string, value: string) => invoke<void>("set_variable", { name, value })
export const deleteVariable = (name: string) => invoke<void>("delete_variable", { name })
export const saveSettings = (changed: Settings) => invoke<void>("save_settings", { changed })
/** The macros in an exported file, turned off and not saved yet. */
export const readExport = (path: string) => invoke<Macro[]>("read_export", { path })
export const writeExport = (path: string, ids?: string[]) => invoke<void>("write_export", { path, ids })
export type Chat = "openai" | "claude" | "gemini"
export const openChat = (chat: Chat) => invoke<void>("open_chat", { chat })
export const connectAi = (draft: AiDraft) => invoke<void>("connect_ai", { draft })
export const disconnectAi = () => invoke<void>("disconnect_ai")
export const listAiModels = (draft: AiDraft) => invoke<string[]>("ai_models", { draft })
export const askAi = (question: string) => invoke<string>("ask_ai", { question })
export const startWithWindows = (on: boolean) => invoke<void>("start_with_windows", { on })
export const recordHotkey = (recording: boolean) => invoke<void>("record_hotkey", { recording })
export const isHotkeyFree = (keys: string) => invoke<boolean>("is_hotkey_free", { keys })

/** The answer to a query, asked again each time something changes in the engine. */
export function useLive<Name extends keyof Queries>(name: Name) {
  const [value, setValue] = useState<Queries[Name]>()

  useEffect(() => {
    let latest = 0
    const refresh = async () => {
      const asked = ++latest
      const answer = await load(name)
      if (asked === latest) setValue(answer)
    }
    const unlisten = listen("changed", refresh)
    void unlisten.then(refresh)
    return () => {
      latest = -1
      void unlisten.then((end) => end())
    }
  }, [name])

  return value
}
