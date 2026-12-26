import { FileInput, Plus, Sparkles } from "lucide-react"
import { useLive } from "../api"
import { useApp } from "../parts/app"
import { useTransfer } from "../parts/transfer"
import { Button, Line, StepSign } from "../parts/ui"
import { useText } from "../text"
import { emptyMacro } from "./MacroList"

export function Welcome() {
  const text = useText()
  const { go } = useApp()
  const { importMacros } = useTransfer()
  const examples = useLive("examples") ?? []

  return (
    <div className="page welcome">
      <header>
        <h1>{text.welcome.title}</h1>
        <p>{text.welcome.hint}</p>
      </header>
      <ul>
        {examples.map(({ enabled: _, ...example }) => (
          <li key={example.id}>
            <h2>{example.name}</h2>
            <span className="route">
              {example.triggers.map((trigger, index) => (
                <StepSign kind="when" key={index} step={trigger} />
              ))}
              <Line />
              {example.actions.slice(0, 1).map((action, index) => (
                <StepSign
                  kind="do"
                  key={index}
                  step={action}
                  after={example.actions.length > 1 ? text.list.others(example.actions.length - 1) : undefined}
                />
              ))}
            </span>
            <Button
              look="primary"
              aria-label={text.welcome.useNamed(example.name)}
              onClick={() => go({ screen: "editor", macro: example, isNew: true })}
            >
              {text.welcome.use}
            </Button>
          </li>
        ))}
      </ul>
      <div className="tools">
        <Button icon={Sparkles} onClick={() => go({ screen: "assistant" })}>
          {text.assistant.openLong}
        </Button>
        <Button
          icon={Plus}
          onClick={() => go({ screen: "editor", macro: emptyMacro(text.editor.newName), isNew: true })}
        >
          {text.welcome.empty}
        </Button>
        <Button icon={FileInput} onClick={() => void importMacros()}>
          {text.import.openLong}
        </Button>
      </div>
    </div>
  )
}
