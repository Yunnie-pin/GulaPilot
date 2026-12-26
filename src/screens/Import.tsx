import { Check, CircleCheck, type LucideIcon, Minus, TriangleAlert } from "lucide-react"
import { useState } from "react"
import { type Macro, saveMacro } from "../api"
import { review } from "../logic/review"
import { useApp } from "../parts/app"
import { type Review, ReviewedMacro } from "../parts/review"
import { Button } from "../parts/ui"
import { type Text, useText } from "../text"

type Decision = "saved" | "skipped"

function summarize({ risky, triggers, others }: Review, text: Text): [LucideIcon, string] {
  if (risky.length > 0) return [TriangleAlert, text.import.risks(risky.length)]
  if (triggers.length > 0) return [Minus, text.import.missingTriggers(triggers.length)]
  if (others.length > 0) return [Minus, text.import.missing(others.length)]
  return [CircleCheck, text.import.safe]
}

export function ImportScreen({ file, macros }: { file: string; macros: Macro[] }) {
  const text = useText()
  const { go, attempt } = useApp()
  const [decisions, setDecisions] = useState<Record<number, Decision>>({})
  const [open, setOpen] = useState(0)

  const nameOf = (macro: Macro) => macro.name.trim() || text.editor.newName
  const saved = macros.filter((_, index) => decisions[index] === "saved").length
  const macro = macros[open]
  const isDone = Object.keys(decisions).length === macros.length

  if (isDone || !macro) {
    return (
      <div className="page imported">
        <h1>{text.import.result(saved, macros.length - saved)}</h1>
        <p>{text.import.resultHint}</p>
        <ul>
          {macros.map((macro, index) => (
            <li key={index}>
              <strong>{nameOf(macro)}</strong>
              <span>{text.import[decisions[index] ?? "skipped"]}</span>
            </li>
          ))}
        </ul>
        <Button look="primary" onClick={() => go({ screen: "macros" })}>
          {text.import.done}
        </Button>
      </div>
    )
  }

  const decision = decisions[open]

  const decide = (decision: Decision) => {
    const next = { ...decisions, [open]: decision }
    setDecisions(next)
    setOpen(Math.max(0, macros.findIndex((_, index) => !next[index])))
  }
  const save = async () => {
    const copy = { ...macro, id: crypto.randomUUID(), name: nameOf(macro), enabled: false }
    if (await attempt(saveMacro(copy))) decide("saved")
  }

  return (
    <div className="page import">
      <header>
        <h1>{text.import.title}</h1>
        <p>{text.import.hint}</p>
      </header>
      <div role="group" aria-label={text.import.macros} className="tabs">
        {macros.map((macro, index) => {
          const decided = decisions[index]
          const [Icon, note] = decided ? [Check, text.import[decided]] : summarize(review(macro), text)
          return (
            <button type="button" key={index} aria-pressed={index === open} onClick={() => setOpen(index)}>
              <strong>{nameOf(macro)}</strong>
              <span>
                <Icon size={16} aria-hidden />
                {note}
              </span>
            </button>
          )
        })}
      </div>
      <ReviewedMacro
        key={open}
        macro={macro}
        origin={text.import.position(open + 1, macros.length, file)}
        decided={decision && text.import[decision]}
      >
        {(isRead) => (
          <>
            <Button onClick={() => decide("skipped")}>{text.import.skip}</Button>
            <Button icon={Check} look="primary" disabled={!isRead} onClick={() => void save()}>
              {text.save}
            </Button>
          </>
        )}
      </ReviewedMacro>
    </div>
  )
}
