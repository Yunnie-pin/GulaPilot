import { useRef, useState } from "react"
import { askAi, type Macro } from "../api"
import { writeMacro } from "../logic/assistant"

type Writing =
  | { state: "idle" | "working" | "unusable" }
  | { state: "failed"; reason: string }
  | { state: "done"; macro: Macro }

/** Lives as long as the window, so that an answer that was paid for is not lost when the user looks at another screen. */
export function useWriter() {
  const [request, setRequest] = useState("")
  const [writing, setWriting] = useState<Writing>({ state: "idle" })
  const latest = useRef(0)

  const write = async (question: string, old?: Macro) => {
    const run = ++latest.current
    const ask = (question: string) => (run === latest.current ? askAi(question) : Promise.reject(new Error("cancelled")))
    setWriting({ state: "working" })
    const result = await writeMacro(question, ask, old).then(
      (macro): Writing => (macro ? { state: "done", macro } : { state: "unusable" }),
      (reason: unknown): Writing => ({ state: "failed", reason: String(reason) }),
    )
    if (run === latest.current) setWriting(result)
  }
  /** Also stops waiting for an answer. */
  const reset = () => {
    latest.current++
    setWriting({ state: "idle" })
  }
  return { request, setRequest, writing, write, reset }
}

export type Writer = ReturnType<typeof useWriter>
