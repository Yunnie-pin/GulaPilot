import { Minus } from "lucide-react"
import { type ReactNode, useId, useState } from "react"
import type { Action, Macro } from "../api"
import type { Section } from "../logic/draft"
import { isAvailable, isRisky, reveal, review } from "../logic/review"
import { describeStep, fieldsOf } from "../logic/steps"
import { type Text, useText } from "../text"
import { Sign, type SignKind, StepSign } from "./ui"

export type Review = ReturnType<typeof review>

const KINDS = { triggers: "when", constraints: "if", actions: "do" } as const satisfies Record<Section, SignKind>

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

type ReviewedMacroProps = {
  macro: Macro
  /** Where the macro came from. */
  origin: string
  /** What to do with it, once its red steps were read. */
  children: (isRead: boolean) => ReactNode
  /** Said instead, after something was done with it. */
  decided?: string
}

export function ReviewedMacro({ macro, origin, children, decided }: ReviewedMacroProps) {
  const text = useText()
  const title = useId()
  const [agreed, setAgreed] = useState(false)
  const found = review(macro)
  const isRisky = found.risky.length > 0
  const { constraints = [] } = macro

  return (
    <div className="review">
      <section className="tree" aria-labelledby={title}>
        <header>
          <h2 id={title}>{macro.name.trim() || text.editor.newName}</h2>
          <p>{origin}</p>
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
      <div className="findings">
        <Findings found={found} />
        {decided ? (
          <p role="status">{decided}</p>
        ) : (
          <footer>
            {isRisky && (
              <label className="check">
                <input type="checkbox" checked={agreed} onChange={({ target }) => setAgreed(target.checked)} />
                {text.import.agree}
              </label>
            )}
            <div className="tools">{children(!isRisky || agreed)}</div>
          </footer>
        )}
      </div>
    </div>
  )
}
