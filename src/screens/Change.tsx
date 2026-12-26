import { ArrowLeft, Check } from "lucide-react"
import { useEffect, useState } from "react"
import type { Macro } from "../api"
import { changeFor, compare, hidePrivate, merge } from "../logic/change"
import { AskAi } from "../parts/ask"
import { ReviewedMacro } from "../parts/review"
import { Button, IconButton } from "../parts/ui"
import { useWriter } from "../parts/writer"
import { useText } from "../text"

type ChangeProps = { macro: Macro; onClose: () => void; onChange: (changed: Macro) => void }

/** Lets an AI change the macro in the editor, without showing it anything private. */
export function ChangeScreen({ macro, onClose, onChange }: ChangeProps) {
  const text = useText()
  const writer = useWriter()
  const [reviewed, setReviewed] = useState<Macro>()
  /** The request after which the macro was still the same. */
  const [failed, setFailed] = useState<string>()
  const { masked, restore } = hidePrivate(macro)
  const t = text.change
  useEffect(() => writer.reset, [])

  const show = (answer: Macro) => {
    const changed = merge(macro, restore(answer))
    const { isChanged, risky } = compare(macro, changed)
    setFailed(isChanged ? undefined : writer.request)
    if (risky.length > 0) setReviewed(changed)
    else if (isChanged) onChange(changed)
  }

  return (
    <>
      {reviewed && (
        <div className="page import">
          <header>
            <h1>{t.reviewTitle}</h1>
            <p>{t.reviewHint}</p>
          </header>
          <ReviewedMacro macro={reviewed} origin={t.origin}>
            {(isRead) => (
              <>
                <Button icon={ArrowLeft} onClick={() => setReviewed(undefined)}>
                  {text.assistant.back}
                </Button>
                <Button icon={Check} look="primary" disabled={!isRead} onClick={() => onChange(reviewed)}>
                  {t.accept}
                </Button>
              </>
            )}
          </ReviewedMacro>
        </div>
      )}
      <div className="page import assistant" hidden={reviewed !== undefined}>
        <div className="title">
          <IconButton icon={ArrowLeft} label={text.picker.back} onClick={onClose} />
          <h1>{t.title(macro.name.trim() || text.editor.newName)}</h1>
        </div>
        <AskAi writer={writer} ask={(request) => changeFor(masked, request, text.language)} old={macro} texts={t} onMacro={show}>
          {failed === writer.request && writer.writing.state === "idle" && <p role="status">{t.same}</p>}
        </AskAi>
      </div>
    </>
  )
}
