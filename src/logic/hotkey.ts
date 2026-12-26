type Press = Pick<KeyboardEvent, "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">

const MODIFIER = /^(Control|Alt|Shift|Meta)/
const FUNCTION_KEY = /^F\d+$/

/** The keys as the engine reads them, once more than a modifier is held. */
export function readKeys({ code, ctrlKey, altKey, shiftKey, metaKey }: Press) {
  if (!code || MODIFIER.test(code)) return undefined
  const held = [ctrlKey && "Ctrl", altKey && "Alt", shiftKey && "Shift", metaKey && "Super"]
  return [...held.filter((key) => key !== false), code.replace(/^(Key|Digit)/, "")].join("+")
}

/** A shortcut that leaves ordinary typing alone. */
export function readHotkey(press: Press) {
  const canStandAlone = FUNCTION_KEY.test(press.code)
  return press.ctrlKey || press.altKey || press.metaKey || canStandAlone ? readKeys(press) : undefined
}

const NAMES: Record<string, string> = {
  Super: "Win",
  Escape: "Esc",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
}

export const hotkeyNames = (keys: string) => keys.split("+").filter(Boolean).map((key) => NAMES[key] ?? key)
