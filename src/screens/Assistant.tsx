import { ArrowLeft, ArrowRight, Copy, ExternalLink, Pencil, Plug, Sparkles, X } from "lucide-react"
import { useEffect, useState } from "react"
import { type Chat, type Macro, openChat, useLive } from "../api"
import { askFor, readAnswer } from "../logic/assistant"
import { review } from "../logic/review"
import { AiDialog, aiName } from "../parts/ai"
import { useApp } from "../parts/app"
import { ReviewedMacro } from "../parts/review"
import { Button } from "../parts/ui"
import type { Writer } from "../parts/writer"
import { useText } from "../text"

const CHATS = [
  ["openai", "ChatGPT"],
  ["claude", "Claude"],
  ["gemini", "Gemini"],
] as const satisfies [Chat, string][]

/** Asks through a chat app: the user carries the request there and the answer back. */
function ChatApp({ request, onMacro }: { request: string; onMacro: (macro: Macro) => void }) {
  const text = useText()
  const { attempt } = useApp()
  const [answer, setAnswer] = useState("")
  const [copied, setCopied] = useState<string>()
  const [isUnreadable, setIsUnreadable] = useState(false)
  const t = text.assistant
  const isEmpty = request.trim() === ""

  const copy = async (chat?: Chat) => {
    const copying = navigator.clipboard.writeText(askFor(request, text.language)).catch(() => Promise.reject(t.copyFailed))
    if (!(await attempt(copying))) return
    setCopied(request)
    if (chat) await attempt(openChat(chat))
  }
  const read = () => {
    const macro = readAnswer(answer)
    setIsUnreadable(!macro)
    if (macro) onMacro(macro)
  }

  return (
    <>
      <section>
        <h2>{t.send}</h2>
        <p>{t.sendHint}</p>
        <div className="tools">
          {CHATS.map(([chat, name]) => (
            <Button key={chat} icon={ExternalLink} disabled={isEmpty} onClick={() => void copy(chat)}>
              {name}
            </Button>
          ))}
          <Button icon={Copy} look="ghost" disabled={isEmpty} onClick={() => void copy()}>
            {t.copy}
          </Button>
        </div>
        <p role="status">{copied === request && t.copied}</p>
      </section>
      <section>
        <label className="field">
          {t.answer}
          <textarea
            value={answer}
            placeholder={t.answerHint}
            spellCheck={false}
            onChange={({ target }) => {
              setAnswer(target.value)
              setIsUnreadable(false)
            }}
          />
        </label>
        {isUnreadable && (
          <p role="alert" className="bad">
            {t.unreadable}
          </p>
        )}
        <div className="tools">
          <Button icon={ArrowRight} look="primary" disabled={answer.trim() === ""} onClick={read}>
            {t.read}
          </Button>
        </div>
      </section>
    </>
  )
}

export function AssistantScreen({ writer }: { writer: Writer }) {
  const text = useText()
  const { go } = useApp()
  const connection = useLive("ai_connection")
  const [reviewed, setReviewed] = useState<Macro>()
  const [isConnecting, setIsConnecting] = useState(false)
  const { request, setRequest, writing, write, reset } = writer
  const t = text.assistant
  const isWorking = writing.state === "working"

  const edit = (macro: Macro) => go({ screen: "editor", macro, isNew: true, isGuessed: true })
  const show = (macro: Macro) => {
    const { risky, triggers, others } = review(macro)
    if (risky.length + triggers.length + others.length > 0) setReviewed(macro)
    else edit(macro)
  }
  useEffect(() => {
    if (writing.state !== "done") return
    reset()
    show(writing.macro)
  }, [writing])

  if (connection === undefined) return null

  const chatApp = <ChatApp request={request} onMacro={show} />
  return (
    <>
      {reviewed && (
        <div className="page import">
          <header>
            <h1>{text.import.title}</h1>
            <p>{t.reviewHint}</p>
          </header>
          <ReviewedMacro macro={reviewed} origin={t.origin}>
            {(isRead) => (
              <>
                <Button icon={ArrowLeft} onClick={() => setReviewed(undefined)}>
                  {t.back}
                </Button>
                <Button icon={Pencil} look="primary" disabled={!isRead} onClick={() => edit(reviewed)}>
                  {t.edit}
                </Button>
              </>
            )}
          </ReviewedMacro>
        </div>
      )}
      <div className="page import assistant" hidden={reviewed !== undefined}>
        <header>
          <h1>{t.title}</h1>
          <p>{connection ? t.hintConnected : t.hint}</p>
        </header>
        <section>
          <label className="field">
            {t.request}
            <textarea
              value={request}
              maxLength={2000}
              autoFocus
              readOnly={isWorking}
              onChange={({ target }) => setRequest(target.value)}
            />
          </label>
          <div role="group" aria-label={t.ideas} className="ideas">
            {t.idea.map((idea) => (
              <button type="button" key={idea} disabled={isWorking} onClick={() => setRequest(idea)}>
                {idea}
              </button>
            ))}
          </div>
          {connection && (
            <>
              <div className="tools">
                {isWorking ? (
                  <Button icon={X} onClick={reset}>
                    {text.cancel}
                  </Button>
                ) : (
                  <Button
                    icon={Sparkles}
                    look="primary"
                    disabled={request.trim() === ""}
                    onClick={() => void write(askFor(request, text.language))}
                  >
                    {t.write}
                  </Button>
                )}
                <span role="status">{isWorking && t.working}</span>
              </div>
              {writing.state === "failed" && (
                <p role="alert" className="bad">
                  {writing.reason}
                </p>
              )}
              {writing.state === "unusable" && (
                <p role="alert" className="bad">
                  {t.unusable}
                </p>
              )}
              <p>{t.writeHint(aiName(connection), connection.model)}</p>
            </>
          )}
        </section>
        {connection ? (
          <details>
            <summary>{t.useChat}</summary>
            {chatApp}
          </details>
        ) : (
          <>
            {chatApp}
            <section>
              <h2>{t.connect}</h2>
              <p>{t.connectHint}</p>
              <div className="tools">
                <Button icon={Plug} onClick={() => setIsConnecting(true)}>
                  {text.ai.connect}
                </Button>
              </div>
            </section>
          </>
        )}
      </div>
      {isConnecting && <AiDialog connection={connection} onClose={() => setIsConnecting(false)} />}
    </>
  )
}
