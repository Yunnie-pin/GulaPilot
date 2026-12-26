import { Play, Square, TriangleAlert } from "lucide-react"
import { useState } from "react"
import { describeStatus, describeStep } from "./describe"
import { type MacroView, run, setEnabled, stop, useMacros } from "./macros"

const report = (error: unknown) => String(error)

function MacroRow({ view, onError }: { view: MacroView; onError: (message: string) => void }) {
  const { macro, enabled, result, problem } = view
  const [action, ...others] = macro.actions
  const failed = problem !== null || result?.state === "failed"

  return (
    <li className={enabled ? undefined : "off"}>
      <button
        type="button"
        role="switch"
        className="switch"
        aria-checked={enabled}
        aria-label={`Aktifkan ${macro.name}`}
        onClick={() => setEnabled(macro.id, !enabled).catch((error: unknown) => onError(report(error)))}
      />
      <div className="name">
        <h2>{macro.name}</h2>
        <p role="status" className={failed ? "failed" : undefined}>
          {failed && <TriangleAlert size={16} aria-hidden />}
          {describeStatus(view)}
        </p>
      </div>
      <div className="route">
        <span className="sign when">{macro.triggers.map(describeStep).join(" atau ")}</span>
        <span className="line" aria-hidden />
        {macro.constraints?.map((condition, index) => (
          <span className="stop" key={index}>
            <span className="sign if">{describeStep(condition)}</span>
            <span className="line" aria-hidden />
          </span>
        ))}
        {action && (
          <span className="sign do">
            {describeStep(action)}
            {others.length > 0 && `, +${others.length} lagi`}
          </span>
        )}
      </div>
      <button type="button" className="icon" aria-label={`Jalankan ${macro.name} sekarang`} onClick={() => void run(macro.id)}>
        <Play size={20} aria-hidden />
      </button>
    </li>
  )
}

export function App() {
  const macros = useMacros()
  const [error, setError] = useState<string>()
  if (!macros) return null

  return (
    <main>
      <header>
        <h1>Makro</h1>
        {macros.some(({ result }) => result?.state === "running") && (
          <button type="button" className="danger" onClick={() => void stop()}>
            <Square size={18} aria-hidden />
            Hentikan
          </button>
        )}
      </header>
      {error && (
        <p role="alert" className="failed">
          {error}
        </p>
      )}
      <ul>
        {macros.map((view) => (
          <MacroRow key={view.macro.id} view={view} onError={setError} />
        ))}
      </ul>
      {macros.length === 0 && <p>Belum ada makro.</p>}
      <p>Menutup jendela ini tidak menghentikan GulaPilot. Aplikasi tetap menunggu di tray.</p>
    </main>
  )
}
