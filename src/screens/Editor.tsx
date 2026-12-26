import { getCurrentWindow } from "@tauri-apps/api/window"
import { ArrowLeft, Check, MousePointerClick, Pencil, Play, Undo2 } from "lucide-react"
import { useEffect, useRef, useState } from "react"
import { type Macro, type Progress, run, saveMacro } from "../api"
import { add, allSteps, type Draft, edit, find, open, type Place, toAction, toMacro, undo } from "../logic/draft"
import { needsCheck } from "../logic/assistant"
import { isComplete } from "../logic/steps"
import { type Route, useApp } from "../parts/app"
import { describeReason } from "../parts/result"
import { Button, Dialog, IconButton } from "../parts/ui"
import { type Text, useText } from "../text"
import { StepPanel } from "./StepPanel"
import { StepPicker } from "./StepPicker"
import { StepTree } from "./StepTree"

type EditorProps = {
  macro: Macro
  isNew: boolean
  isGuessed?: boolean
  result?: Progress
  /** Where the user wants to go; the editor first asks about changes that are not saved. */
  next?: Route
  onLeave: (to: Route) => void
  onStay: () => void
}

/** Why the draft cannot be saved yet. */
function findProblem(draft: Draft, text: Text) {
  if (!draft.name.trim()) return text.editor.needsName
  if (draft.actions.length === 0) return text.editor.needsAction
  if (!allSteps(draft).every((step) => isComplete(toAction(step)))) return text.editor.incomplete
  return undefined
}

function describeTry(result: Progress | undefined, text: Text) {
  if (result?.state === "running") return text.list.running
  if (result?.state === "completed") return text.editor.tried
  return result && (describeReason(result, text) ?? text.history.results[result.state])
}

export function Editor({ macro, isNew, isGuessed = false, result, next, onLeave, onStay }: EditorProps) {
  const text = useText()
  const { go, attempt } = useApp()
  const [history, setHistory] = useState(() => ({ past: [] as Draft[], present: open(macro) }))
  const [saved, setSaved] = useState(isNew ? undefined : history.present)
  const [selected, setSelected] = useState<number>()
  /** Steps with a guess of the AI that the user has not looked at. */
  const [guessed, setGuessed] = useState<ReadonlySet<number>>(
    () => new Set(isGuessed ? allSteps(history.present).filter((step) => needsCheck(toAction(step))).map(({ key }) => key) : []),
  )
  const [picking, setPicking] = useState<Place>()
  const [problem, setProblem] = useState<string>()
  const [hasTried, setHasTried] = useState(false)
  const [isClosing, setIsClosing] = useState(false)

  const draft = history.present
  const isDirty = draft !== saved && (!isNew || isGuessed || saved !== undefined || history.past.length > 0)
  const step = selected === undefined ? undefined : find(draft, selected)

  const select = (key: number | undefined) => {
    setSelected(key)
    setGuessed(new Set([...guessed].filter((guess) => guess !== key)))
  }
  const update = (changed: Draft, group?: string) => {
    setHistory((history) => edit(history, changed, group))
    setProblem(undefined)
    setHasTried(false)
  }
  const check = () => {
    const found = findProblem(draft, text)
    setProblem(found)
    return !found
  }
  const save = async () => {
    if (!check() || !(await attempt(saveMacro(toMacro(draft))))) return false
    setSaved(draft)
    return true
  }
  const tryNow = async () => {
    if (check() && (await attempt(run(toMacro(draft))))) setHasTried(true)
  }

  const keys = useRef({ save, undo: () => {} })
  keys.current = { save, undo: () => setHistory(undo) }
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!event.ctrlKey || event.altKey || document.querySelector("dialog[open]")) return
      const command = { s: keys.current.save, z: keys.current.undo }[event.key.toLowerCase()]
      if (!command) return
      event.preventDefault()
      void command()
    }
    window.addEventListener("keydown", onKeyDown)
    return () => window.removeEventListener("keydown", onKeyDown)
  }, [])

  useEffect(() => {
    if (!isDirty) return
    const unlisten = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault()
      setIsClosing(true)
    })
    return () => void unlisten.then((end) => end())
  }, [isDirty])

  useEffect(() => {
    if (next && !isDirty) onLeave(next)
  }, [next, isDirty, onLeave])

  const leave = () => (isClosing ? void getCurrentWindow().destroy() : next && onLeave(next))
  const stay = () => {
    setIsClosing(false)
    onStay()
  }
  const tried = hasTried ? describeTry(result, text) : undefined

  if (picking) {
    return (
      <StepPicker
        place={picking}
        onClose={() => setPicking(undefined)}
        onPick={(action) => {
          const added = add(draft, picking, action)
          update(added.draft)
          setSelected(added.key)
          setPicking(undefined)
        }}
      />
    )
  }

  return (
    <div className="editor">
      <header>
        <IconButton icon={ArrowLeft} label={text.editor.back} onClick={() => go({ screen: "macros" })} />
        <label className="title">
          <input
            aria-label={text.editor.name}
            value={draft.name}
            maxLength={60}
            onChange={(event) => update({ ...draft, name: event.target.value }, "name")}
          />
          <Pencil size={18} aria-hidden />
        </label>
        <div className="tools">
          <span role="status" className={problem || (hasTried && result?.state === "failed") ? "bad" : undefined}>
            {problem ?? tried ?? (isDirty ? text.editor.unsaved : saved ? (draft.enabled === false ? text.import.saved : text.editor.saved) : "")}
          </span>
          <IconButton
            icon={Undo2}
            label={text.editor.undo}
            disabled={history.past.length === 0}
            onClick={() => setHistory(undo)}
          />
          <Button icon={Play} onClick={() => void tryNow()}>
            {text.editor.run}
          </Button>
          <Button icon={Check} look="primary" disabled={draft === saved} onClick={() => void save()}>
            {text.save}
          </Button>
        </div>
      </header>
      <div className="columns">
        <StepTree
          draft={draft}
          selected={selected}
          showIncomplete={problem !== undefined}
          guessed={guessed}
          onSelect={select}
          onAdd={setPicking}
          onChange={update}
        />
        <section className="panel" aria-label={text.editor.panel}>
          {step ? (
            <StepPanel key={step.key} step={step} draft={draft} onChange={update} />
          ) : (
            <>
              <MousePointerClick size={28} aria-hidden />
              <h2>{text.editor.nothing}</h2>
              <p>{text.editor.nothingHint}</p>
            </>
          )}
        </section>
      </div>
      {isDirty && (next || isClosing) && (
        <Dialog title={text.editor.leave} hint={text.editor.leaveHint} onClose={stay}>
          <footer>
            <Button look="ghost" onClick={leave}>
              {text.editor.discard}
            </Button>
            <Button onClick={stay}>{text.cancel}</Button>
            <Button look="primary" onClick={async () => ((await save()) ? leave() : stay())}>
              {text.save}
            </Button>
          </footer>
        </Dialog>
      )}
    </div>
  )
}
