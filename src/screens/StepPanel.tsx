import type { Params } from "../api"
import { change, type Draft, type DraftStep, setCondition } from "../logic/draft"
import { CONDITIONS, fieldsOf, STEPS, valueOf } from "../logic/steps"
import { FieldInput } from "../parts/fields"
import { type Text, useText } from "../text"

type FieldsProps = { type: string; params: Params; onChange: (param: string, value: string) => void }

function Fields({ type, params, onChange }: FieldsProps) {
  const text = useText()
  const fields = fieldsOf({ type, params })
  if (!fields) return <p>{text.editor.unknown}</p>
  return fields.map((field) => (
    <FieldInput
      key={`${type}-${field.param}`}
      field={field}
      value={valueOf(field, params)}
      onChange={(value) => onChange(field.param, value)}
    />
  ))
}

type StepPanelProps = { step: DraftStep; draft: Draft; onChange: (draft: Draft, group?: string) => void }

export function StepPanel({ step, draft, onChange }: StepPanelProps) {
  const text = useText()
  const { key, type, params, condition } = step
  const nameOf = (type: string) => text.steps[type as keyof Text["steps"]] ?? type
  const hint = text.hints[type]

  return (
    <>
      <header>
        <h2>{nameOf(type)}</h2>
        {hint && <p>{hint}</p>}
      </header>
      {type !== "if" && (
        <Fields
          type={type}
          params={params}
          onChange={(param, value) => onChange(change(draft, key, { [param]: value }), `${key}-${param}`)}
        />
      )}
      {type === "if" && (
        <>
          <label className="field">
            {text.fields.condition}
            <select
              value={condition?.type ?? ""}
              onChange={({ target }) =>
                onChange(setCondition(draft, key, { type: target.value, params: STEPS[target.value]?.start }))
              }
            >
              {!condition && <option value="">{text.input.choose}</option>}
              {condition && !CONDITIONS.includes(condition.type) && <option>{condition.type}</option>}
              {CONDITIONS.map((type) => (
                <option key={type} value={type}>
                  {nameOf(type)}
                </option>
              ))}
            </select>
          </label>
          {condition && (
            <Fields
              type={condition.type}
              params={condition.params ?? {}}
              onChange={(param, value) => {
                const changed = { ...condition, params: { ...condition.params, [param]: value } }
                onChange(setCondition(draft, key, changed), `${key}-${param}`)
              }}
            />
          )}
        </>
      )}
    </>
  )
}
