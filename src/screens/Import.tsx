import { Check, CircleCheck, type LucideIcon, Minus, TriangleAlert } from "lucide-react"
import { useId, useState } from "react"
import { type Action, type Macro, saveMacro } from "../api"
import type { Section } from "../logic/draft"
import { describeStep, fieldsOf } from "../logic/steps"
import { isAvailable, isRisky, reveal, review } from "../logic/review"
import { useApp } from "../parts/app"
import { Button, Sign, type SignKind, StepSign } from "../parts/ui"
import { type Text, useText } from "../text"

type Decision = "saved" | "skipped"
type Review = ReturnType<typeof review>

const KINDS = { triggers: "when", constraints: "if", actions: "do" } as const satisfies Record<Section, SignKind>

function summarize({ risky, triggers, others }: Review, text: Text): [LucideIcon, string] {
  if (risky.length > 0) return [TriangleAlert, text.import.risks(risky.length)]
  if (triggers.length > 0) return [Minus, text.import.missingTriggers(triggers.length)]
  if (others.length > 0) return [Minus, text.import.missing(others.length)]
  return [CircleCheck, text.import.safe]
}

function ReviewSign({ section, step }: { section: Section; step: Action }) {
  const text = useText()
  const { condition } = step
  const missing = !isAvailable(section, step) ? step : condition && !isAvailable("constraints", condition) ? condition : undefined
  if (missing) {
    return (
      <Sign kind="gone" icon={Minus}>
        {text.import[missing.type in text.phone ? "onlyPhone" : "unknown"](describeStep(step, text))}
      </Sign>
    )
  }
  const kind = section === "actions" && isRisky(step) ? "stop" : condition ? "if" : KINDS[section]
  return <StepSign kind={kind} step={step} />
}

function Steps({ section, steps, isLast }: { section: Section; steps: Action[]; isLast: boolean }) {
  const text = useText()
  return (
    <ol>
      {steps.map((step, index) => {
        const branches = (["then", "otherwise"] as const).filter((name) => step[name]?.length)
        return (
          <li key={index} className={isLast && index === steps.length - 1 ? "step end" : "step"}>
            <div className="step-row">
              <ReviewSign section={section} step={step} />
            </div>
            {branches.length > 0 && (
              <ol>
                {branches.map((name) => (
                  <li key={name} className="branch">
                    <h3>{text.editor[name]}</h3>
                    <Steps section={section} steps={step[name] ?? []} isLast={name === branches.at(-1)} />
                  </li>
                ))}
              </ol>
            )}
          </li>
        )
      })}
    </ol>
  )
}

/** Everything the action holds, also what its sign leaves out. */
function Contents({ action }: { action: Action }) {
  const text = useText()
  const labels = new Map(fieldsOf(action)?.map(({ param, label }) => [param, text.fields[label]]))
  const params = Object.entries(action.params ?? {}).filter(([, value]) => value !== "")
  return (
    <dl>
      {params.map(([param, value]) => (
        <div key={param}>
          <dt>{labels.get(param) ?? param}</dt>
          <dd>{reveal(value)}</dd>
        </div>
      ))}
    </dl>
  )
}

function Findings({ found }: { found: Review }) {
  const text = useText()
  const { risky, triggers, others } = found
  const isMissing = triggers.length + others.length > 0
  return (
    <>
      {risky.length > 0 && (
        <section>
          <h2 className="bad">{text.import.riskTitle}</h2>
          {[...new Set(risky.map(({ type }) => type))].map((type) => (
            <div key={type} className="risk">
              <h3>{text.steps[type as keyof Text["steps"]]}</h3>
              <p>{text.import.riskReasons[type]}</p>
              {risky.filter((action) => action.type === type).map((action, index) => <Contents key={index} action={action} />)}
            </div>
          ))}
        </section>
      )}
      {isMissing && (
        <section>
          <h2>{text.import.missingTitle}</h2>
          {triggers.length > 0 && <p>{text.import.missingTriggerHint}</p>}
          {others.length > 0 && <p>{text.import.missingHint}</p>}
        </section>
      )}
      {risky.length === 0 && !isMissing && (
        <section>
          <h2>{text.import.safeTitle}</h2>
          <p>{text.import.safeHint}</p>
        </section>
      )}
    </>
  )
}

export function ImportScreen({ file, macros }: { file: string; macros: Macro[] }) {
  const text = useText()
  const { go, attempt } = useApp()
  const title = useId()
  const [decisions, setDecisions] = useState<Record<number, Decision>>({})
  const [agreed, setAgreed] = useState<Record<number, boolean>>({})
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

  const found = review(macro)
  const decision = decisions[open]
  const isBlocked = found.risky.length > 0 && !agreed[open]
  const { constraints = [] } = macro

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
      <div className="review">
        <section className="tree" aria-labelledby={title}>
          <header>
            <h2 id={title}>{nameOf(macro)}</h2>
            <p>{text.import.position(open + 1, macros.length, file)}</p>
          </header>
          <div>
            <h2>{text.editor.triggers}</h2>
            {macro.triggers.length > 0 ? (
              <Steps section="triggers" steps={macro.triggers} isLast={false} />
            ) : (
              <ol>
                <li className="step">
                  <div className="step-row">
                    <Sign kind="when">{text.manual}</Sign>
                  </div>
                </li>
              </ol>
            )}
            {constraints.length > 0 && <h2>{text.editor.constraints}</h2>}
            <Steps section="constraints" steps={constraints} isLast={false} />
            <h2>{text.editor.actions}</h2>
            <Steps section="actions" steps={macro.actions} isLast />
          </div>
        </section>
        <div className="findings" key={open}>
          <Findings found={found} />
          {decision ? (
            <p role="status">{text.import[decision]}</p>
          ) : (
            <footer>
              {found.risky.length > 0 && (
                <label className="check">
                  <input
                    type="checkbox"
                    checked={agreed[open] === true}
                    onChange={({ target }) => setAgreed({ ...agreed, [open]: target.checked })}
                  />
                  {text.import.agree}
                </label>
              )}
              <div className="tools">
                <Button onClick={() => decide("skipped")}>{text.import.skip}</Button>
                <Button icon={Check} look="primary" disabled={isBlocked} onClick={() => void save()}>
                  {text.save}
                </Button>
              </div>
            </footer>
          )}
        </div>
      </div>
    </div>
  )
}
