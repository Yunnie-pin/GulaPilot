import { History, OctagonX, Settings, TriangleAlert, Variable, Workflow, X } from "lucide-react"
import { useCallback, useEffect, useMemo, useState } from "react"
import { stop, useLive } from "./api"
import { AppContext, type Route, type Screen } from "./parts/app"
import { Button, IconButton } from "./parts/ui"
import { useWriter } from "./parts/writer"
import { AssistantScreen } from "./screens/Assistant"
import { Editor } from "./screens/Editor"
import { HistoryScreen } from "./screens/History"
import { ImportScreen } from "./screens/Import"
import { MacroList } from "./screens/MacroList"
import { SettingsScreen } from "./screens/Settings"
import { VariablesScreen } from "./screens/Variables"
import { TEXTS, TextContext } from "./text"

const NAV = [
  ["macros", Workflow],
  ["history", History],
  ["variables", Variable],
  ["settings", Settings],
] as const satisfies [Screen, unknown][]

export function App() {
  const settings = useLive("load_settings")
  const macros = useLive("macros")
  const latest = useLive("latest")
  const writer = useWriter()
  const [route, setRoute] = useState<Route>({ screen: "macros" })
  /** Where the user wants to go while the editor still has changes to save. */
  const [next, setNext] = useState<Route>()
  const [error, setError] = useState<string>()

  useEffect(() => {
    if (!settings) return
    document.documentElement.lang = settings.language
    document.documentElement.dataset.theme = settings.theme
  }, [settings])

  const isEditing = route.screen === "editor"
  const go = useCallback((to: Route) => (isEditing ? setNext(to) : setRoute(to)), [isEditing])
  const attempt = useCallback(async (work: Promise<unknown>) => {
    try {
      await work
      setError(undefined)
      return true
    } catch (reason) {
      setError(String(reason))
      return false
    }
  }, [])
  const actions = useMemo(() => ({ go, attempt }), [go, attempt])

  if (!settings || !macros || !latest) return null
  const text = TEXTS[settings.language]
  const running = Object.values(latest).filter(({ state }) => state === "running").length
  const waiting = macros.filter(
    ({ enabled, macro }) => enabled && macro.triggers.length > 0 && latest[macro.id]?.state !== "running",
  ).length
  const status = running > 0 ? text.running(running, waiting) : macros.length === 0 ? text.none : text.waiting(waiting)

  return (
    <TextContext value={text}>
      <AppContext value={actions}>
        <aside>
          <div className="brand">
            <img src="/icon.svg" alt="" width={42} height={42} />
            GulaPilot
          </div>
          <nav aria-label={text.mainMenu}>
            {NAV.map(([screen, Icon]) => {
              const isCurrent = route.screen === screen || (screen === "macros" && (isEditing || route.screen === "import" || route.screen === "assistant"))
              return (
                <button type="button" key={screen} aria-current={isCurrent ? "page" : undefined} onClick={() => go({ screen })}>
                  <Icon size={20} aria-hidden />
                  {text.nav[screen]}
                </button>
              )
            })}
          </nav>
          <div className="status">
            <p role="status">{status}</p>
            <Button icon={OctagonX} look="danger" disabled={running === 0} onClick={() => void attempt(stop())}>
              {text.stop}
            </Button>
          </div>
        </aside>
        <main>
          {error && (
            <div role="alert" className="alert">
              <TriangleAlert size={20} aria-hidden />
              <span>{error}</span>
              <IconButton icon={X} label={text.close} onClick={() => setError(undefined)} />
            </div>
          )}
          {route.screen === "macros" && <MacroList macros={macros} latest={latest} />}
          {route.screen === "history" && <HistoryScreen macros={macros} />}
          {route.screen === "variables" && <VariablesScreen macros={macros} />}
          {route.screen === "settings" && <SettingsScreen settings={settings} hasMacros={macros.length > 0} />}
          {route.screen === "import" && <ImportScreen file={route.file} macros={route.macros} />}
          {route.screen === "assistant" && <AssistantScreen writer={writer} />}
          {route.screen === "editor" && (
            <Editor
              key={route.macro.id}
              macro={route.macro}
              isNew={route.isNew}
              isGuessed={route.isGuessed}
              result={latest[route.macro.id]}
              next={next}
              onLeave={(to) => {
                setNext(undefined)
                setRoute(to)
              }}
              onStay={() => setNext(undefined)}
            />
          )}
        </main>
      </AppContext>
    </TextContext>
  )
}
