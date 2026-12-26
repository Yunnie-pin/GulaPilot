import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { useEffect, useState } from "react"

export type Params = Record<string, string>

export type Step = { type: string; params?: Params }

export type Macro = {
  id: string
  name: string
  triggers: Step[]
  constraints?: Step[]
  actions: Step[]
}

export type Progress =
  | { state: "running" | "completed" | "busy" | "stopped" }
  | { state: "skipped"; condition: string }
  | { state: "failed"; action: string; reason: string }

export type MacroView = { macro: Macro; enabled: boolean; result: Progress | null; problem: string | null }

export const run = (id: string) => invoke<void>("run", { id })
export const stop = () => invoke<void>("stop")
export const setEnabled = (id: string, enabled: boolean) => invoke<void>("set_enabled", { id, enabled })

export function useMacros() {
  const [macros, setMacros] = useState<MacroView[]>()

  useEffect(() => {
    const refresh = async () => setMacros(await invoke<MacroView[]>("macros"))
    const unlisten = listen("changed", refresh)
    void unlisten.then(refresh)
    return () => void unlisten.then((end) => end())
  }, [])

  return macros
}
