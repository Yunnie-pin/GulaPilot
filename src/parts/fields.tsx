import { open as choosePath } from "@tauri-apps/plugin-dialog"
import { CircleCheck, FolderOpen, Keyboard, TriangleAlert } from "lucide-react"
import { useEffect, useId, useState } from "react"
import { isHotkeyFree, load, recordHotkey } from "../api"
import { formatNumber } from "../logic/format"
import { hotkeyNames, readHotkey, readKeys } from "../logic/hotkey"
import { type Field, isFilled, placeName } from "../logic/steps"
import { type Text, useText } from "../text"
import { Button, Keys, Segments } from "./ui"

type ValueProps = { value: string; onChange: (value: string) => void }

type InputProps = ValueProps & { field: Field }

/** Hands over the keys pressed while it records, without starting the macros that wait for them. */
function useRecording(onPress: (event: KeyboardEvent, end: () => void) => void) {
  const [isRecording, setIsRecording] = useState(false)

  useEffect(() => {
    if (!isRecording) return
    const silent = recordHotkey(true)
    const end = () => setIsRecording(false)
    const onKeyDown = async (event: KeyboardEvent) => {
      event.preventDefault()
      event.stopPropagation()
      await silent
      onPress(event, end)
    }
    window.addEventListener("keydown", onKeyDown, true)
    window.addEventListener("blur", end)
    return () => {
      window.removeEventListener("keydown", onKeyDown, true)
      window.removeEventListener("blur", end)
      void silent.then(() => recordHotkey(false))
    }
    // Recording goes on while the draft changes around it.
  }, [isRecording])

  return [isRecording, () => setIsRecording(!isRecording)] as const
}

function HotkeyInput({ value, onChange }: ValueProps) {
  const text = useText()
  const [isFree, setIsFree] = useState<boolean>()
  const [isRecording, toggle] = useRecording(async (event, end) => {
    if (event.key === "Escape") return end()
    const keys = readHotkey(event)
    if (!keys) return
    const free = await isHotkeyFree(keys)
    setIsFree(free)
    if (!free) return
    onChange(keys)
    end()
  })

  return (
    <div className="hotkey">
      {value && <Keys names={hotkeyNames(value)} />}
      <Button icon={Keyboard} aria-pressed={isRecording} onClick={toggle}>
        {isRecording ? text.input.recording : value ? text.input.recordOther : text.input.record}
      </Button>
      <span role="status">
        {isFree === true && value && (
          <>
            <CircleCheck size={18} aria-hidden />
            {text.input.free}
          </>
        )}
        {isFree === false && (
          <span className="bad">
            <TriangleAlert size={18} aria-hidden />
            {text.input.taken}
          </span>
        )}
      </span>
    </div>
  )
}

function KeysInput({ value, onChange }: ValueProps) {
  const text = useText()
  const [isRecording, toggle] = useRecording((event, end) => {
    const keys = readKeys(event)
    if (!keys) return
    onChange(keys)
    end()
  })
  return (
    <div className="hotkey">
      {value && <Keys names={hotkeyNames(value)} />}
      <Button icon={Keyboard} aria-pressed={isRecording} onClick={toggle}>
        {isRecording ? text.input.recordingKeys : text.input.recordKeys}
      </Button>
    </div>
  )
}

function DaysInput({ value, onChange }: ValueProps) {
  const text = useText()
  const chosen = value.split(",")
  const days = Object.entries(text.days)
  return (
    <div className="days">
      {days.map(([day, name]) => (
        <button
          type="button"
          key={day}
          aria-pressed={chosen.includes(day)}
          onClick={() =>
            onChange(
              days
                .map(([other]) => other)
                .filter((other) => chosen.includes(other) !== (other === day))
                .join(","),
            )
          }
        >
          {name}
        </button>
      ))}
    </div>
  )
}

const PLACES = { folder: ["{downloads}", "{documents}"], file: ["{trigger.path}"] } as const

function PathInput({ kind, value, onChange }: ValueProps & { kind: keyof typeof PLACES }) {
  const text = useText()
  const isFolder = kind === "folder"
  const places: readonly string[] = PLACES[kind]
  const isOther = value !== "" && !places.includes(value)

  const choose = async () => {
    const path = await choosePath({ directory: isFolder })
    if (path) onChange(path)
  }
  return (
    <div className="paths">
      {places.map((place) => (
        <button type="button" key={place} aria-pressed={place === value} onClick={() => onChange(place)}>
          {placeName(place, text)}
        </button>
      ))}
      <button type="button" aria-pressed={isOther} onClick={() => void choose()}>
        <FolderOpen size={18} aria-hidden />
        <span>{isOther ? value : isFolder ? text.input.chooseFolder : text.input.chooseFile}</span>
      </button>
    </div>
  )
}

function ProgramInput({ id, value, onChange }: ValueProps & { id: string }) {
  const text = useText()
  const [open, setOpen] = useState<string[]>([])
  useEffect(() => void load("programs").then(setOpen), [])
  const programs = new Set(["{browser}", "Code.exe", ...(value ? [value] : []), ...open])
  const choose = async () => {
    const path = await choosePath({ filters: [{ name: text.fields.program, extensions: ["exe"] }] })
    if (path) onChange(path.split(/[\\/]/).at(-1) ?? path)
  }
  return (
    <>
      <select id={id} value={value} onChange={(event) => onChange(event.target.value)}>
        {!value && <option value="">{text.input.choose}</option>}
        {[...programs].map((program) => (
          <option key={program} value={program}>
            {placeName(program, text)}
          </option>
        ))}
      </select>
      <Button icon={FolderOpen} onClick={() => void choose()}>
        {text.input.otherProgram}
      </Button>
    </>
  )
}

function NumberInput({ id, scale = 1, value, onChange }: ValueProps & { id: string; scale?: number }) {
  const show = (value: string) => (scale === 1 || value === "" || Number.isNaN(Number(value)) ? value : String(Number(value) / scale))
  const [typed, setTyped] = useState(show(value))
  const read = (typed: string) => {
    const number = Number(typed.replace(",", "."))
    return scale === 1 || typed.trim() === "" || Number.isNaN(number) ? typed.trim() : String(Math.round(number * scale))
  }
  // An undo changes the value from outside.
  const shown = read(typed) === value ? typed : show(value)
  return (
    <input
      id={id}
      inputMode="decimal"
      value={shown}
      onChange={(event) => {
        setTyped(event.target.value)
        onChange(read(event.target.value))
      }}
    />
  )
}

function hintFor(field: Field, value: string, text: Text) {
  if (field.kind === "text" && field.hint) return text.valueHints[field.hint]
  if (field.kind === "variable" && value && !isFilled(field, value)) return text.input.variable
  if (field.kind === "number" && !isFilled(field, value)) {
    const show = (limit: number) => formatNumber(limit / (field.scale ?? 1), text.language)
    return text.input.range(show(field.min), show(field.max))
  }
  return undefined
}

function Input({ field, id, value, onChange }: InputProps & { id: string }) {
  const text = useText()
  switch (field.kind) {
    case "hotkey":
      return <HotkeyInput value={value} onChange={onChange} />
    case "keys":
      return <KeysInput value={value} onChange={onChange} />
    case "days":
      return <DaysInput value={value} onChange={onChange} />
    case "folder":
    case "file":
      return <PathInput kind={field.kind} value={value} onChange={onChange} />
    case "program":
      return <ProgramInput id={id} value={value} onChange={onChange} />
    case "number":
      return <NumberInput id={id} scale={field.scale} value={value} onChange={onChange} />
    case "choice":
      return (
        <Segments
          label={text.fields[field.label]}
          options={field.options.map((option) => [option, text.options[option]])}
          value={value}
          onChange={onChange}
        />
      )
    case "target":
      return (
        <>
          <input id={id} value={value} spellCheck={false} onChange={(event) => onChange(event.target.value)} />
          <Button
            icon={FolderOpen}
            onClick={async () => {
              const path = await choosePath({})
              if (path) onChange(path)
            }}
          >
            {text.input.chooseApp}
          </Button>
        </>
      )
    default:
      if (field.kind === "text" && field.lines) {
        return <textarea id={id} rows={3} value={value} spellCheck={false} onChange={(event) => onChange(event.target.value)} />
      }
      return (
        <input
          id={id}
          type={field.kind === "time" ? "time" : "text"}
          value={value}
          spellCheck={false}
          onChange={(event) => onChange(event.target.value)}
        />
      )
  }
}

const LABELLED: Field["kind"][] = ["text", "variable", "time", "program", "number", "target", "url"]

export function FieldInput(props: InputProps) {
  const text = useText()
  const id = useId()
  const { field, value } = props
  const hint = hintFor(field, value, text)
  const label = text.fields[field.label]
  const isLabelled = LABELLED.includes(field.kind)
  return (
    <div className="field" role={isLabelled ? undefined : "group"} aria-label={isLabelled ? undefined : label}>
      {isLabelled ? <label htmlFor={id}>{label}</label> : <span>{label}</span>}
      <Input {...props} id={id} />
      {hint && <small>{hint}</small>}
    </div>
  )
}
