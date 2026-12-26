import { ArrowLeft, Search } from "lucide-react"
import { useEffect, useState } from "react"
import type { Action } from "../api"
import type { Place } from "../logic/draft"
import { CATALOG, STEPS } from "../logic/steps"
import { IconButton, Sign, type SignKind } from "../parts/ui"
import { type Text, useText } from "../text"

const KINDS = { triggers: "when", constraints: "if", actions: "do" } as const satisfies Record<string, SignKind>

type StepPickerProps = { place: Place; onPick: (action: Action) => void; onClose: () => void }

export function StepPicker({ place, onPick, onClose }: StepPickerProps) {
  const text = useText()
  const [query, setQuery] = useState("")
  const section = typeof place === "string" ? place : "actions"
  const title = {
    triggers: text.editor.addTrigger,
    constraints: text.editor.addCondition,
    actions: text.editor.addAction,
  }[section]
  const nameOf = ({ type }: Action) => text.steps[type as keyof Text["steps"]]

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => event.key === "Escape" && onClose()
    window.addEventListener("keydown", onKeyDown)
    return () => window.removeEventListener("keydown", onKeyDown)
  }, [onClose])

  const wanted = query.trim().toLowerCase()
  const groups = CATALOG[section]
    .map(({ name, items }) => ({
      name: text.groups[name],
      items: items.filter(
        (item) =>
          (typeof place === "string" || item.type !== "if") &&
          `${nameOf(item)} ${text.groups[name]}`.toLowerCase().includes(wanted),
      ),
    }))
    .filter(({ items }) => items.length > 0)

  return (
    <div className="page picker">
      <header className="top">
        <div className="title">
          <IconButton icon={ArrowLeft} label={text.picker.back} onClick={onClose} />
          <h1>{title}</h1>
        </div>
        <label className="search">
          <Search size={18} aria-hidden />
          <input
            type="search"
            autoFocus
            aria-label={text.picker.search}
            placeholder={text.picker.search}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
      </header>
      {groups.map(({ name, items }) => (
        <section key={name} className="group">
          <h2>{name}</h2>
          <div>
            {items.map((item) => (
              <button type="button" className="pick" key={item.type} onClick={() => onPick(item)}>
                <Sign kind={KINDS[section]} icon={STEPS[item.type]?.icon}>
                  {nameOf(item)}
                </Sign>
              </button>
            ))}
          </div>
        </section>
      ))}
      {groups.length === 0 && <p>{text.picker.nothing}</p>}
    </div>
  )
}
