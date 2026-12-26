import { Download, FileInput, Plug, Unplug } from "lucide-react"
import { type ReactNode, useState } from "react"
import {
  disconnectAi,
  type Language,
  type Settings,
  type SettingsView,
  saveSettings,
  startWithWindows,
  type Theme,
  useLive,
} from "../api"
import { AiDialog, aiName } from "../parts/ai"
import { useApp } from "../parts/app"
import { useTransfer } from "../parts/transfer"
import { Button, Keys, Segments, Switch } from "../parts/ui"
import { useText } from "../text"

const LANGUAGES = [
  ["id", "Indonesia"],
  ["en", "English"],
] as const satisfies [Language, string][]

const THEMES = ["system", "light", "dark"] as const satisfies Theme[]

function Setting({ name, hint, problem, children }: { name: string; hint?: string; problem?: string | null; children: ReactNode }) {
  return (
    <li>
      <div>
        <strong>{name}</strong>
        {hint && <p>{hint}</p>}
        {problem && <p className="bad">{problem}</p>}
      </div>
      {children}
    </li>
  )
}

export function SettingsScreen({ settings, hasMacros }: { settings: SettingsView; hasMacros: boolean }) {
  const text = useText()
  const { attempt } = useApp()
  const { starts_with_windows, emergency_problem, ...own } = settings
  const change = (changed: Partial<Settings>) => void attempt(saveSettings({ ...own, ...changed }))
  const { importMacros, exportMacros } = useTransfer()
  const [exported, setExported] = useState<string>()
  const connection = useLive("ai_connection")
  const [isConnecting, setIsConnecting] = useState(false)
  const t = text.settings

  return (
    <div className="page">
      <h1>{t.title}</h1>
      <ul className="settings">
        <Setting name={t.startup} hint={t.startupHint}>
          <Switch label={t.startup} on={starts_with_windows} onChange={(on) => void attempt(startWithWindows(on))} />
        </Setting>
        <Setting name={t.pause} hint={t.pauseHint}>
          <Switch label={t.pause} on={own.pause_in_full_screen} onChange={(on) => change({ pause_in_full_screen: on })} />
        </Setting>
        <Setting name={t.failures}>
          <Switch label={t.failures} on={own.notify_failures} onChange={(on) => change({ notify_failures: on })} />
        </Setting>
        <Setting name={t.emergency} hint={t.emergencyHint} problem={emergency_problem}>
          <Keys names={["Ctrl", "Alt", "Esc"]} />
        </Setting>
        <Setting name={text.ai.title} hint={connection ? `${aiName(connection)} · ${connection.model}` : text.ai.hint}>
          <div className="tools">
            {connection && (
              <Button icon={Unplug} onClick={() => void attempt(disconnectAi())}>
                {text.ai.disconnect}
              </Button>
            )}
            <Button icon={Plug} disabled={connection === undefined} onClick={() => setIsConnecting(true)}>
              {connection ? text.ai.change : text.ai.connect}
            </Button>
          </div>
        </Setting>
        <Setting name={text.import.files} hint={text.export.hint}>
          <div className="tools">
            <span role="status">{exported && text.export.done(exported)}</span>
            <Button icon={FileInput} onClick={() => void importMacros()}>
              {text.import.open}
            </Button>
            <Button
              icon={Download}
              disabled={!hasMacros}
              onClick={async () => setExported(await exportMacros("GulaPilot"))}
            >
              {text.export.open}
            </Button>
          </div>
        </Setting>
        <Setting name={t.language}>
          <Segments label={t.language} options={LANGUAGES} value={own.language} onChange={(language) => change({ language })} />
        </Setting>
        <Setting name={t.theme}>
          <Segments
            label={t.theme}
            options={THEMES.map((theme) => [theme, t.themes[theme]])}
            value={own.theme}
            onChange={(theme) => change({ theme })}
          />
        </Setting>
      </ul>
      {isConnecting && connection !== undefined && (
        <AiDialog connection={connection} onClose={() => setIsConnecting(false)} />
      )}
    </div>
  )
}
