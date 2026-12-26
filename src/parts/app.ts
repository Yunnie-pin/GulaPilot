import { createContext, useContext } from "react"
import type { Macro } from "../api"

export type Screen = "macros" | "history" | "variables" | "settings"
export type Route =
  | { screen: Screen | "assistant" }
  /** `isGuessed` when an AI made the macro, and its guesses are to be checked. */
  | { screen: "editor"; macro: Macro; isNew: boolean; isGuessed?: boolean }
  | { screen: "import"; file: string; macros: Macro[] }

type AppActions = {
  go: (route: Route) => void
  /** Shows the reason when the work fails. */
  attempt: (work: Promise<unknown>) => Promise<boolean>
}

export const AppContext = createContext<AppActions | undefined>(undefined)

export function useApp() {
  const app = useContext(AppContext)
  if (!app) throw new Error("useApp needs an AppContext")
  return app
}
