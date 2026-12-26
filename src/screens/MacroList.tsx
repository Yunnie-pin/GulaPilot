import { Copy, Download, Ellipsis, FileInput, OctagonX, Play, Plus, Search, Sparkles, Trash2, TriangleAlert } from "lucide-react"
import { Fragment, useState } from "react"
import { deleteMacro, type Macro, type MacroView, type Progress, run, saveMacro, setEnabled, stop } from "../api"
import { formatWhen } from "../logic/format"
import { useApp } from "../parts/app"
import { describeReason } from "../parts/result"
import { useTransfer } from "../parts/transfer"
import { Button, Confirm, IconButton, Line, Sign, StepSign, Switch } from "../parts/ui"
import { type Text, useText } from "../text"
import { Welcome } from "./Welcome"

export const emptyMacro = (name: string): Macro => ({ id: crypto.randomUUID(), name, triggers: [], actions: [] })

function describeStatus({ enabled, last, problem }: MacroView, result: Progress | undefined, text: Text) {
  if (result?.state === "running") return text.list.running
  if (problem) return problem
  if (!enabled) return text.list.off
  if (!last || last.result.state === "running") return text.list.waiting
  const { state } = last.result
  const reason = describeReason(last.result, text)
  const status = text.list[state === "busy" ? "skipped" : state](formatWhen(last.at, text.language))
  return reason ? `${status}: ${reason}` : status
}

function MacroRow({ view, result, onDelete }: { view: MacroView; result?: Progress; onDelete: () => void }) {
  const text = useText()
  const { go, attempt } = useApp()
  const { exportMacros } = useTransfer()
  const { macro, enabled, last, problem } = view
  const isRunning = result?.state === "running"
  const hasFailed = !isRunning && (problem !== null || (enabled && last?.result.state === "failed"))
  const [action, ...others] = macro.actions
  const menu = `menu-${macro.id}`

  return (
    <li className={enabled ? undefined : "off"}>
      <Switch label={text.list.enable(macro.name)} on={enabled} onChange={(on) => void attempt(setEnabled(macro.id, on))} />
      <button type="button" className="macro" onClick={() => go({ screen: "editor", macro, isNew: false })}>
        <span className="name">
          <strong>{macro.name}</strong>
          <span className={hasFailed ? "bad" : undefined}>
            {hasFailed && <TriangleAlert size={15} aria-hidden />}
            {describeStatus(view, result, text)}
          </span>
        </span>
        <span className="route">
          {macro.triggers.length === 0 && <Sign kind="when">{text.manual}</Sign>}
          {macro.triggers.slice(0, 1).map((trigger, index) => (
            <StepSign
              kind="when"
              key={index}
              step={trigger}
              after={macro.triggers.length > 1 ? text.list.others(macro.triggers.length - 1) : undefined}
            />
          ))}
          <Line />
          {macro.constraints?.map((condition, index) => (
            <Fragment key={index}>
              <span className="small">
                <StepSign kind="if" step={condition} />
              </span>
              <Line />
            </Fragment>
          ))}
          {action && (
            <StepSign kind="do" step={action} after={others.length > 0 ? text.list.others(others.length) : undefined} />
          )}
        </span>
      </button>
      {isRunning ? (
        <IconButton icon={OctagonX} className="bad" label={text.list.stop(macro.name)} onClick={() => void attempt(stop())} />
      ) : (
        <IconButton icon={Play} label={text.list.run(macro.name)} onClick={() => void attempt(run(macro))} />
      )}
      <IconButton icon={Ellipsis} label={text.list.more(macro.name)} popoverTarget={menu} />
      <div id={menu} popover="auto" className="menu">
        <button
          type="button"
          popoverTarget={menu}
          onClick={() => {
            const copy = { ...macro, id: crypto.randomUUID(), name: text.list.copyOf(macro.name), enabled: false }
            void attempt(saveMacro(copy))
          }}
        >
          <Copy size={18} aria-hidden />
          {text.list.duplicate}
        </button>
        <button type="button" popoverTarget={menu} onClick={() => void exportMacros(macro.name, [macro.id])}>
          <Download size={18} aria-hidden />
          {text.export.open}
        </button>
        <button type="button" popoverTarget={menu} onClick={onDelete}>
          <Trash2 size={18} aria-hidden />
          {text.remove}
        </button>
      </div>
    </li>
  )
}

export function MacroList({ macros, latest }: { macros: MacroView[]; latest: Record<string, Progress> }) {
  const text = useText()
  const { go, attempt } = useApp()
  const { importMacros } = useTransfer()
  const [query, setQuery] = useState("")
  const [deleting, setDeleting] = useState<Macro>()
  const found = macros.filter(({ macro }) => macro.name.toLowerCase().includes(query.trim().toLowerCase()))
  if (macros.length === 0) return <Welcome />

  return (
    <div className="page">
      <header className="top">
        <h1>{text.list.title}</h1>
        <div className="tools">
          <label className="search">
            <Search size={18} aria-hidden />
            <input
              type="search"
              aria-label={text.list.search}
              placeholder={text.list.search}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
          </label>
          <Button icon={FileInput} onClick={() => void importMacros()}>
            {text.import.open}
          </Button>
          <Button icon={Sparkles} onClick={() => go({ screen: "assistant" })}>
            {text.assistant.open}
          </Button>
          <Button
            icon={Plus}
            look="primary"
            onClick={() => go({ screen: "editor", macro: emptyMacro(text.editor.newName), isNew: true })}
          >
            {text.list.add}
          </Button>
        </div>
      </header>
      <ul className="macros">
        {found.map((view) => (
          <MacroRow key={view.macro.id} view={view} result={latest[view.macro.id]} onDelete={() => setDeleting(view.macro)} />
        ))}
      </ul>
      {found.length === 0 && <p>{text.list.nothing}</p>}
      {deleting && (
        <Confirm
          title={text.list.remove(deleting.name)}
          hint={text.list.removeHint}
          action={text.remove}
          onConfirm={() => void attempt(deleteMacro(deleting.id))}
          onClose={() => setDeleting(undefined)}
        />
      )}
    </div>
  )
}
