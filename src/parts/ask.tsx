import { ArrowRight, Copy, ExternalLink, Plug, Sparkles, X } from "lucide-react"
import { type ReactNode, useEffect, useState } from "react"
import { type Chat, type Macro, openChat, useLive } from "../api"
import { readAnswer } from "../logic/assistant"
import { useText } from "../text"
import { AiDialog, aiName } from "./ai"
import { useApp } from "./app"
import { Button } from "./ui"
import type { Writer } from "./writer"

const CHATS = [
  ["openai", "ChatGPT"],
  ["claude", "Claude"],
  ["gemini", "Gemini"],
] as const satisfies [Chat, string][]

/** Asks through a chat app: the user carries the request there and the answer back. */
function ChatApp({ question, hint, onMacro }: { question?: string; hint: string; onMacro: (macro: Macro) => void }) {
  const text = useText()
  const { attempt } = useApp()
  const [answer, setAnswer] = useState("")
  const [copied, setCopied] = useState<string>()
  const [isUnreadable, setIsUnreadable] = useState(false)
  const t = text.assistant

  const copy = async (chat?: Chat) => {
    if (!question) return
    const copying = navigator.clipboard.writeText(question).catch(() => Promise.reject(t.copyFailed))
    if (!(await attempt(copying))) return
    setCopied(question)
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
        <p>{hint}</p>
        <div className="tools">
          {CHATS.map(([chat, name]) => (
            <Button key={chat} icon={ExternalLink} disabled={!question} onClick={() => void copy(chat)}>
              {name}
            </Button>
          ))}
          <Button icon={Copy} look="ghost" disabled={!question} onClick={() => void copy()}>
            {t.copy}
          </Button>
        </div>
        <p role="status">{copied !== undefined && copied === question && t.copied}</p>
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

type AskAiProps = {
  writer: Writer
  /** What the AI is asked, for the request of the user. */
  ask: (request: string) => string
  /** The macro that the AI is asked to change. */
  old?: Macro
  texts: { hint: string; hintConnected: string; request: string; write: string; working: string; notice: string; sendHint: string }
  onMacro: (macro: Macro) => void
  children?: ReactNode
}

/** Asks for a macro through the AI that the user connected, or through a chat app. */
export function AskAi({ writer, ask, old, texts, onMacro, children }: AskAiProps) {
  const text = useText()
  const connection = useLive("ai_connection")
  const [isConnecting, setIsConnecting] = useState(false)
  const { request, setRequest, writing, write, reset } = writer
  const t = text.assistant
  const isWorking = writing.state === "working"
  const question = request.trim() === "" ? undefined : ask(request)

  useEffect(() => {
    if (writing.state !== "done") return
    reset()
    onMacro(writing.macro)
  }, [writing])

  if (connection === undefined) return null

  const problem = writing.state === "failed" ? writing.reason : writing.state === "unusable" ? t.unusable : undefined
  const chatApp = <ChatApp question={question} hint={texts.sendHint} onMacro={onMacro} />
  return (
    <>
      <p>{connection ? texts.hintConnected : texts.hint}</p>
      <section>
        <label className="field">
          {texts.request}
          <textarea
            value={request}
            maxLength={2000}
            autoFocus
            readOnly={isWorking}
            onChange={({ target }) => setRequest(target.value)}
          />
        </label>
        {children}
        {connection && (
          <>
            <div className="tools">
              {isWorking ? (
                <Button icon={X} onClick={reset}>
                  {text.cancel}
                </Button>
              ) : (
                <Button icon={Sparkles} look="primary" disabled={!question} onClick={() => question && void write(question, old)}>
                  {texts.write}
                </Button>
              )}
              <span role="status">{isWorking && texts.working}</span>
            </div>
            {problem && (
              <p role="alert" className="bad">
                {problem}
              </p>
            )}
            <p>
              {texts.notice} {t.goesTo(aiName(connection), connection.model)}
            </p>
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
      {isConnecting && <AiDialog connection={connection} onClose={() => setIsConnecting(false)} />}
    </>
  )
}
