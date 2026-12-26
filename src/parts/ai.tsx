import { ListRestart } from "lucide-react"
import { useState } from "react"
import { type AiDraft, type AiService, type AiView, connectAi, listAiModels } from "../api"
import { useText } from "../text"
import { Button, Dialog } from "./ui"

type Service = { name: string; website: string; model: string }

const SERVICES: Record<Exclude<AiService, "custom">, Service> = {
  claude: { name: "Claude (Anthropic)", website: "platform.claude.com", model: "claude-opus-5-6" },
  openai: { name: "ChatGPT (OpenAI)", website: "platform.openai.com", model: "" },
  gemini: { name: "Gemini (Google)", website: "aistudio.google.com", model: "" },
  deepseek: { name: "DeepSeek", website: "platform.deepseek.com", model: "" },
  openrouter: { name: "OpenRouter", website: "openrouter.ai", model: "" },
}

const ORDER = ["claude", "openai", "gemini", "deepseek", "openrouter", "custom"] as const satisfies AiService[]

const serviceOf = (provider: AiService) => (provider === "custom" ? undefined : SERVICES[provider])

const savedDraft = ({ provider, address, model }: AiView): AiDraft => ({ provider, address, model, key: "" })

const emptyDraft = (provider: AiService): AiDraft => ({ provider, address: "", model: serviceOf(provider)?.model ?? "", key: "" })

/** Where descriptions go: the name of the service, or the address of the user's own server. */
export const aiName = ({ provider, address }: AiView) => serviceOf(provider)?.name ?? address

export function AiDialog({ connection, onClose }: { connection: AiView | null; onClose: () => void }) {
  const text = useText()
  const [draft, setDraft] = useState<AiDraft>(connection ? savedDraft(connection) : emptyDraft("claude"))
  const [models, setModels] = useState<string[]>()
  const [isBusy, setIsBusy] = useState(false)
  const [problem, setProblem] = useState<string>()
  const t = text.ai
  const service = serviceOf(draft.provider)
  const hasKey = connection?.has_key && connection.provider === draft.provider && connection.address === draft.address.trim()
  const canAsk = service ? hasKey || draft.key.trim() !== "" : draft.address.trim() !== ""

  const change = (changed: Partial<AiDraft>) => {
    setDraft({ ...draft, ...changed })
    if (!("model" in changed)) setModels(undefined)
    setProblem(undefined)
  }
  const work = async (task: () => Promise<void>) => {
    setIsBusy(true)
    setProblem(undefined)
    await task().catch((reason: unknown) => setProblem(String(reason)))
    setIsBusy(false)
  }
  const showModels = () =>
    work(async () => {
      const found = await listAiModels(draft)
      if (found.length === 0) return setProblem(t.noModels)
      setModels(found)
      if (!found.includes(draft.model)) setDraft({ ...draft, model: "" })
    })
  const save = () =>
    work(async () => {
      await connectAi(draft)
      onClose()
    })

  return (
    <Dialog title={t.title} hint={t.notice} onClose={onClose}>
      <form
        className="ai"
        onSubmit={(event) => {
          event.preventDefault()
          void save()
        }}
      >
        <fieldset disabled={isBusy}>
          <label className="field">
            {t.service}
            <select
              value={draft.provider}
              onChange={({ target }) => {
                const provider = ORDER.find((one) => one === target.value) ?? "claude"
                change(connection?.provider === provider ? savedDraft(connection) : emptyDraft(provider))
                setModels(undefined)
              }}
            >
              {ORDER.map((provider) => (
                <option key={provider} value={provider}>
                  {serviceOf(provider)?.name ?? t.custom}
                </option>
              ))}
            </select>
          </label>
          {!service && (
            <label className="field">
              {t.address}
              <input
                value={draft.address}
                required
                spellCheck={false}
                placeholder="http://localhost:11434/v1"
                onChange={({ target }) => change({ address: target.value })}
              />
              <small>{t.addressHint}</small>
            </label>
          )}
          <label className="field">
            {t.key}
            <input
              type="password"
              value={draft.key}
              required={service !== undefined && !hasKey}
              autoComplete="off"
              onChange={({ target }) => change({ key: target.value })}
            />
            <small>
              {hasKey ? t.keySaved : service ? t.keyHint(service.website) : t.keyOptional} {t.keyStored}
            </small>
          </label>
          <div className="field">
            <label htmlFor="ai-model">{t.model}</label>
            <div className="model">
              {models ? (
                <select id="ai-model" value={draft.model} required onChange={({ target }) => change({ model: target.value })}>
                  <option value="">{text.input.choose}</option>
                  {models.map((model) => (
                    <option key={model}>{model}</option>
                  ))}
                </select>
              ) : (
                <input
                  id="ai-model"
                  value={draft.model}
                  required
                  pattern=".*\S.*"
                  spellCheck={false}
                  onChange={({ target }) => change({ model: target.value })}
                />
              )}
              <Button icon={ListRestart} disabled={!canAsk} onClick={() => void showModels()}>
                {t.showModels}
              </Button>
            </div>
          </div>
        </fieldset>
        {problem && (
          <p role="alert" className="bad">
            {problem}
          </p>
        )}
        <footer>
          <Button onClick={onClose}>{text.cancel}</Button>
          <Button type="submit" look="primary" disabled={isBusy}>
            {text.save}
          </Button>
        </footer>
      </form>
    </Dialog>
  )
}
