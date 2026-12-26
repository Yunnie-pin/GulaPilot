import { ArrowLeft, Pencil } from "lucide-react"
import { useState } from "react"
import type { Macro } from "../api"
import { askFor } from "../logic/assistant"
import { review } from "../logic/review"
import { useApp } from "../parts/app"
import { AskAi } from "../parts/ask"
import { ReviewedMacro } from "../parts/review"
import { Button } from "../parts/ui"
import type { Writer } from "../parts/writer"
import { useText } from "../text"

export function AssistantScreen({ writer }: { writer: Writer }) {
  const text = useText()
  const { go } = useApp()
  const [reviewed, setReviewed] = useState<Macro>()
  const t = text.assistant

  const edit = (macro: Macro) => go({ screen: "editor", macro, isNew: true, isGuessed: true })
  const show = (macro: Macro) => {
    const { risky, triggers, others } = review(macro)
    if (risky.length + triggers.length + others.length > 0) setReviewed(macro)
    else edit(macro)
  }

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
        <h1>{t.title}</h1>
        <AskAi writer={writer} ask={(request) => askFor(request, text.language)} texts={t} onMacro={show}>
          <div role="group" aria-label={t.ideas} className="ideas">
            {t.idea.map((idea) => (
              <button type="button" key={idea} disabled={writer.writing.state === "working"} onClick={() => writer.setRequest(idea)}>
                {idea}
              </button>
            ))}
          </div>
        </AskAi>
      </div>
    </>
  )
}
