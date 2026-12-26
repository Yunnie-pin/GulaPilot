import { ArrowLeft, ArrowRight, Copy, ExternalLink, Pencil } from "lucide-react"
import { useState } from "react"
import { type Chat, type Macro, openChat } from "../api"
import { askFor, readAnswer } from "../logic/assistant"
import { review } from "../logic/review"
import { useApp } from "../parts/app"
import { ReviewedMacro } from "../parts/review"
import { Button } from "../parts/ui"
import { useText } from "../text"

const CHATS = [
  ["openai", "ChatGPT"],
  ["claude", "Claude"],
  ["gemini", "Gemini"],
] as const satisfies [Chat, string][]

export function AssistantScreen() {
  const text = useText()
  const { go, attempt } = useApp()
  const [request, setRequest] = useState("")
  const [answer, setAnswer] = useState("")
  const [isCopied, setIsCopied] = useState(false)
  const [isUnreadable, setIsUnreadable] = useState(false)
  const [reviewed, setReviewed] = useState<Macro>()
  const t = text.assistant
  const isEmpty = request.trim() === ""

  const describe = (request: string) => {
    setRequest(request)
    setIsCopied(false)
  }
  const copy = async (chat?: Chat) => {
    const copying = navigator.clipboard.writeText(askFor(request, text.language)).catch(() => Promise.reject(t.copyFailed))
    if (!(await attempt(copying))) return
    setIsCopied(true)
    if (chat) await attempt(openChat(chat))
  }
  const edit = (macro: Macro) => go({ screen: "editor", macro, isNew: true, isGuessed: true })
  const read = () => {
    const macro = readAnswer(answer)
    setIsUnreadable(!macro)
    if (!macro) return
    const { risky, triggers, others } = review(macro)
    if (risky.length + triggers.length + others.length > 0) setReviewed(macro)
    else edit(macro)
  }

  if (reviewed) {
    return (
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
    )
  }

  return (
    <div className="page import assistant">
      <header>
        <h1>{t.title}</h1>
        <p>{t.hint}</p>
      </header>
      <section>
        <label className="field">
          {t.request}
          <textarea value={request} maxLength={2000} autoFocus onChange={({ target }) => describe(target.value)} />
        </label>
        <div role="group" aria-label={t.ideas} className="ideas">
          {t.idea.map((idea) => (
            <button type="button" key={idea} onClick={() => describe(idea)}>
              {idea}
            </button>
          ))}
        </div>
      </section>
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
        <p role="status">{isCopied && t.copied}</p>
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
    </div>
  )
}
