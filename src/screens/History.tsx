import { Play, Trash2, Workflow } from "lucide-react"
import { useState } from "react"
import { clearHistory, type Entry, type MacroView, type Progress, run, useLive } from "../api"
import { formatDuration, formatWhen } from "../logic/format"
import { useApp } from "../parts/app"
import { describeReason, describeTrigger, RESULT_ICONS } from "../parts/result"
import { Button, Confirm, Segments } from "../parts/ui"
import { type Text, useText } from "../text"

const FILTERS = ["all", "completed", "failed", "skipped"] as const
type Filter = (typeof FILTERS)[number]

const isShown = (state: Progress["state"], filter: Filter) =>
  filter === "all" || state === filter || (filter === "skipped" && state === "busy")

function Row({ entry }: { entry: Entry }) {
  const text = useText()
  const { state } = entry.result
  const Icon = RESULT_ICONS[state]
  const reason = describeReason(entry.result, text)
  const hasRun = state !== "skipped" && state !== "busy"
  return (
    <tr className={state === "failed" ? "failed" : undefined}>
      <td>{formatWhen(entry.at, text.language)}</td>
      <th scope="row">{entry.name}</th>
      <td>{describeTrigger(entry, text)}</td>
      <td>
        <span className={state === "failed" ? "result bad" : "result"}>
          <Icon size={18} aria-hidden />
          {text.history.results[state]}
        </span>
        {reason && <small>{reason}</small>}
      </td>
      <td>{hasRun && formatDuration(entry.millis, text.language)}</td>
    </tr>
  )
}

/** The latest failure of a macro that has not worked since. */
function findFailure(entries: Entry[]) {
  const seen = new Set<string>()
  return entries.find(({ id, result }) => {
    if (seen.has(id) || result.state === "busy" || result.state === "skipped") return false
    seen.add(id)
    return result.state === "failed"
  })
}

function Failure({ entry, view }: { entry: Entry; view: MacroView }) {
  const text = useText()
  const { go, attempt } = useApp()
  if (entry.result.state !== "failed") return null
  const { action, reason } = entry.result
  return (
    <section className="note">
      <div>
        <h2>
          {action
            ? text.history.stoppedAt(entry.name, text.steps[action as keyof Text["steps"]] ?? action)
            : text.history.held(entry.name)}
        </h2>
        <p>{reason}</p>
      </div>
      <Button icon={Workflow} onClick={() => go({ screen: "editor", macro: view.macro, isNew: false })}>
        {text.history.open}
      </Button>
      <Button icon={Play} look="primary" onClick={() => void attempt(run(view.macro))}>
        {text.history.repeat}
      </Button>
    </section>
  )
}

export function HistoryScreen({ macros }: { macros: MacroView[] }) {
  const text = useText()
  const { attempt } = useApp()
  const entries = useLive("history")
  const [filter, setFilter] = useState<Filter>("all")
  const [isClearing, setIsClearing] = useState(false)
  if (!entries) return null

  const { columns, results } = text.history
  const shown = entries.filter(({ result }) => isShown(result.state, filter))
  const failure = findFailure(entries)
  const failed = failure && macros.find(({ macro }) => macro.id === failure.id)

  return (
    <div className="page">
      <header className="top">
        <h1>{text.history.title}</h1>
        {entries.length > 0 && (
          <div className="tools">
            <Segments
              label={text.history.filter}
              options={FILTERS.map((option) => [option, option === "all" ? text.history.all : results[option]])}
              value={filter}
              onChange={setFilter}
            />
            <Button icon={Trash2} look="ghost" onClick={() => setIsClearing(true)}>
              {text.history.clear}
            </Button>
          </div>
        )}
      </header>
      {failure && failed && <Failure entry={failure} view={failed} />}
      {shown.length > 0 ? (
        <table className="history">
          <thead>
            <tr>
              <th scope="col">{columns.when}</th>
              <th scope="col">{columns.macro}</th>
              <th scope="col">{columns.trigger}</th>
              <th scope="col">{columns.result}</th>
              <th scope="col">{columns.time}</th>
            </tr>
          </thead>
          <tbody>
            {shown.map((entry, index) => (
              <Row key={entries.length - index} entry={entry} />
            ))}
          </tbody>
        </table>
      ) : (
        <p>{entries.length === 0 ? text.history.empty : text.history.noneFound}</p>
      )}
      {isClearing && (
        <Confirm
          title={`${text.history.clear}?`}
          hint={text.history.clearHint}
          action={text.remove}
          onConfirm={() => void attempt(clearHistory())}
          onClose={() => setIsClearing(false)}
        />
      )}
    </div>
  )
}
