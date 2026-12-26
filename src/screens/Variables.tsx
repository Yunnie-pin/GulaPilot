import { Pencil, Plus, Trash2 } from "lucide-react"
import { useState } from "react"
import { deleteVariable, type MacroView, setVariable, useLive } from "../api"
import { usesVariable } from "../logic/steps"
import { useApp } from "../parts/app"
import { Button, Confirm, Dialog, IconButton } from "../parts/ui"
import { useText } from "../text"

type Edited = { name: string; value: string; isNew: boolean }

function VariableDialog({ edited, onClose }: { edited: Edited; onClose: () => void }) {
  const text = useText()
  const { attempt } = useApp()
  const [name, setName] = useState(edited.name)
  const [value, setValue] = useState(edited.value)
  return (
    <Dialog title={edited.isNew ? text.variables.add : text.variables.edit(edited.name)} onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          void attempt(setVariable(name.trim(), value))
          onClose()
        }}
      >
        {edited.isNew && (
          <label className="field">
            {text.variables.columns.name}
            <input
              value={name}
              required
              autoFocus
              pattern="[A-Za-z_][A-Za-z0-9_]*"
              title={text.input.variable}
              spellCheck={false}
              onChange={(event) => setName(event.target.value)}
            />
            <small>{text.input.variable}</small>
          </label>
        )}
        <label className="field">
          {text.variables.columns.value}
          <input value={value} autoFocus={!edited.isNew} onChange={(event) => setValue(event.target.value)} />
        </label>
        <footer>
          <Button onClick={onClose}>{text.cancel}</Button>
          <Button type="submit" look="primary">
            {text.save}
          </Button>
        </footer>
      </form>
    </Dialog>
  )
}

export function VariablesScreen({ macros }: { macros: MacroView[] }) {
  const text = useText()
  const { attempt } = useApp()
  const variables = useLive("variables")
  const [edited, setEdited] = useState<Edited>()
  const [deleting, setDeleting] = useState<string>()
  if (!variables) return null

  const { columns } = text.variables
  const rows = Object.entries(variables)
  const usedIn = (name: string) => macros.filter(({ macro }) => usesVariable(macro, name)).map(({ macro }) => macro.name)

  return (
    <div className="page">
      <header className="top">
        <div>
          <h1>{text.variables.title}</h1>
          <p>{text.variables.hint}</p>
        </div>
        <Button icon={Plus} look="primary" onClick={() => setEdited({ name: "", value: "", isNew: true })}>
          {text.variables.add}
        </Button>
      </header>
      {rows.length === 0 ? (
        <p>{text.variables.empty}</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th scope="col">{columns.name}</th>
              <th scope="col">{columns.value}</th>
              <th scope="col">{columns.used}</th>
              <th scope="col">
                <span className="hidden">{columns.tools}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map(([name, value]) => (
              <tr key={name}>
                <th scope="row">{`{${name}}`}</th>
                <td>{value}</td>
                <td>{usedIn(name).join(", ")}</td>
                <td className="buttons">
                  <IconButton
                    icon={Pencil}
                    label={text.variables.edit(name)}
                    onClick={() => setEdited({ name, value, isNew: false })}
                  />
                  <IconButton icon={Trash2} label={text.variables.remove(name)} onClick={() => setDeleting(name)} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <section className="note">
        <div>
          <h2>{text.variables.howTo}</h2>
          <p>{text.variables.howToText(rows[0]?.[0] ?? text.variables.example)}</p>
        </div>
      </section>
      {edited && <VariableDialog edited={edited} onClose={() => setEdited(undefined)} />}
      {deleting !== undefined && (
        <Confirm
          title={text.variables.removeTitle(deleting)}
          hint={text.variables.removeHint}
          action={text.remove}
          onConfirm={() => void attempt(deleteVariable(deleting))}
          onClose={() => setDeleting(undefined)}
        />
      )}
    </div>
  )
}
