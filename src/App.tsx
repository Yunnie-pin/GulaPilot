import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { Calculator, Keyboard, Play, TriangleAlert } from "lucide-react"
import { useEffect, useState } from "react"

type Status = {
  name: string
  hotkey: string
  action: string
  runs: number
  error: string | null
}

const describe = ({ runs, error }: Status) => error ?? (runs ? `Sudah berjalan ${runs} kali` : "Menunggu")

export function App() {
  const [status, setStatus] = useState<Status>()

  useEffect(() => {
    const unlisten = listen<Status>("status", ({ payload }) => setStatus(payload))
    void unlisten.then(() => invoke<Status>("status")).then(setStatus)
    return () => void unlisten.then((stop) => stop())
  }, [])

  if (!status) return null

  return (
    <main>
      <h1>Makro</h1>
      <section className="macro">
        <div>
          <h2>{status.name}</h2>
          <p role="status" className={status.error ? "failed" : undefined}>
            {status.error && <TriangleAlert size={16} aria-hidden />}
            {describe(status)}
          </p>
        </div>
        <div className="route">
          <span className="sign when">
            <Keyboard size={20} aria-hidden />
            {status.hotkey}
          </span>
          <span className="line" aria-hidden />
          <span className="sign do">
            <Calculator size={20} aria-hidden />
            {status.action}
          </span>
        </div>
        <button type="button" onClick={() => void invoke("run")}>
          <Play size={18} aria-hidden />
          Coba sekarang
        </button>
      </section>
      <p className="hint">Menutup jendela ini tidak menghentikan GulaPilot. Aplikasi tetap menunggu di tray.</p>
    </main>
  )
}
