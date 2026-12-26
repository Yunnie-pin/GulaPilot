import { ArrowDown, ArrowUp, Eye, GripVertical, Plus, Trash2, TriangleAlert } from "lucide-react"
import { type PointerEvent as ReactPointerEvent, type ReactNode, useRef, useState } from "react"
import { type Draft, type DraftStep, move, type Place, remove, toAction } from "../logic/draft"
import { describeStep, isComplete } from "../logic/steps"
import { IconButton, type SignKind, StepSign } from "../parts/ui"
import { useText } from "../text"

type StepTreeProps = {
  draft: Draft
  selected?: number
  showIncomplete: boolean
  guessed: ReadonlySet<number>
  onSelect: (key: number | undefined) => void
  onAdd: (place: Place) => void
  onChange: (draft: Draft, group?: string) => void
}

const DRAG_START = 6

/** Reorders the steps of one list while the pointer moves; the whole drag is undone at once. */
function useDrag({ draft, onChange }: StepTreeProps) {
  const [dragging, setDragging] = useState<number>()
  const latest = useRef(draft)
  latest.current = draft

  const grab = (key: number, event: ReactPointerEvent<HTMLElement>) => {
    const handle = event.currentTarget
    const list = handle.closest("ol")
    if (event.button !== 0 || !list) return
    const startY = event.clientY
    const group = `drag-${key}-${event.timeStamp}`
    let isMoving = false
    handle.setPointerCapture(event.pointerId)

    const onMove = ({ clientY }: PointerEvent) => {
      if (!isMoving && Math.abs(clientY - startY) < DRAG_START) return
      isMoving = true
      setDragging(key)
      const rows = [...list.children].filter((row): row is HTMLElement => row instanceof HTMLElement && !!row.dataset.step)
      const from = rows.findIndex((row) => row.dataset.step === String(key))
      const isPast = (row: HTMLElement) => {
        const { top, height } = row.getBoundingClientRect()
        return clientY > top + height / 2
      }
      const to = rows.filter((row, index) => index !== from && isPast(row)).length
      const moved = move(latest.current, key, to)
      if (moved !== latest.current) onChange(moved, group)
    }
    const onEnd = () => {
      setDragging(undefined)
      handle.removeEventListener("pointermove", onMove)
      handle.removeEventListener("lostpointercapture", onEnd)
    }
    handle.addEventListener("pointermove", onMove)
    handle.addEventListener("lostpointercapture", onEnd)
  }
  return { dragging, grab }
}

export function StepTree(props: StepTreeProps) {
  const { draft, selected, showIncomplete, guessed, onSelect, onAdd, onChange } = props
  const text = useText()
  const { dragging, grab } = useDrag(props)

  const row = (step: DraftStep, kind: SignKind, index: number, steps: DraftStep[]): ReactNode => {
    const { key } = step
    const action = toAction(step)
    const isSelected = key === selected
    const isBranch = step.type === "if"
    const isMissing = showIncomplete && !isComplete(action)
    return (
      <li key={key} data-step={key} className={key === dragging ? "step dragging" : "step"}>
        <div className="step-row">
          <button
            type="button"
            className="pick"
            aria-pressed={isSelected}
            onClick={() => onSelect(isSelected ? undefined : key)}
          >
            <StepSign kind={isBranch ? "if" : kind} step={action} />
          </button>
          {isMissing && (
            <span className="missing bad">
              <TriangleAlert size={18} aria-hidden />
              {text.editor.fillIn}
            </span>
          )}
          {!isMissing && guessed.has(key) && (
            <span className="missing">
              <Eye size={18} aria-hidden />
              {text.assistant.check}
            </span>
          )}
          {kind === "do" && steps.length > 1 && (
            <IconButton
              icon={GripVertical}
              className="grip"
              label={text.editor.drag(describeStep(action, text))}
              onPointerDown={(event) => grab(key, event)}
            />
          )}
          {isSelected && kind === "do" && (
            <>
              <IconButton
                icon={ArrowUp}
                label={text.editor.up}
                disabled={index === 0}
                onClick={() => onChange(move(draft, key, index - 1))}
              />
              <IconButton
                icon={ArrowDown}
                label={text.editor.down}
                disabled={index === steps.length - 1}
                onClick={() => onChange(move(draft, key, index + 1))}
              />
            </>
          )}
          {isSelected && (
            <>
              <IconButton icon={Trash2} label={text.editor.remove} onClick={() => onChange(remove(draft, key))} />
              <span className="pointer" aria-hidden />
            </>
          )}
        </div>
        {isBranch && (
          <ol>
            {branch("then", step)}
            {branch("otherwise", step)}
          </ol>
        )}
      </li>
    )
  }

  const addButton = (place: Place, label: string, last = false) => (
    <li className={last ? "add last" : "add"}>
      <button type="button" onClick={() => onAdd(place)}>
        <Plus size={17} aria-hidden />
        {label}
      </button>
    </li>
  )

  const branch = (name: "then" | "otherwise", step: DraftStep) => (
    <li className="branch">
      <h3>{text.editor[name]}</h3>
      <ol>
        {step[name].map((inner, index, steps) => row(inner, "do", index, steps))}
        {addButton({ key: step.key, branch: name }, text.editor.addAction, name === "otherwise")}
      </ol>
    </li>
  )

  return (
    <section className="tree" aria-label={text.editor.steps}>
      <h2>{text.editor.triggers}</h2>
      <ol>
        {draft.triggers.map((step, index, steps) => row(step, "when", index, steps))}
        {addButton("triggers", text.editor.addTrigger)}
      </ol>
      <h2>{text.editor.constraints}</h2>
      <ol>
        {draft.constraints.map((step, index, steps) => row(step, "if", index, steps))}
        {addButton("constraints", text.editor.addCondition)}
      </ol>
      <h2>{text.editor.actions}</h2>
      <ol>
        {draft.actions.map((step, index, steps) => row(step, "do", index, steps))}
        {addButton("actions", text.editor.addAction, true)}
      </ol>
    </section>
  )
}
