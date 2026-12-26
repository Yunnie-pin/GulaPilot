import { type LucideIcon, X } from "lucide-react"
import { type ButtonHTMLAttributes, type ReactNode, useEffect, useRef } from "react"
import type { Action } from "../api"
import { describeStep, stepIcon } from "../logic/steps"
import { useText } from "../text"

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & { icon?: LucideIcon; look?: "primary" | "danger" | "ghost" }

export function Button({ icon: Icon, look, className = "", children, ...rest }: ButtonProps) {
  return (
    <button type="button" className={`button ${look ?? ""} ${className}`} {...rest}>
      {Icon && <Icon size={18} aria-hidden />}
      {children}
    </button>
  )
}

type IconButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & { icon: LucideIcon; label: string }

export function IconButton({ icon: Icon, label, className = "", ...rest }: IconButtonProps) {
  return (
    <button type="button" className={`icon-button ${className}`} aria-label={label} title={label} {...rest}>
      <Icon size={20} aria-hidden />
    </button>
  )
}

export function Switch({ label, on, onChange }: { label: string; on: boolean; onChange: (on: boolean) => void }) {
  return (
    <button type="button" role="switch" className="switch" aria-checked={on} aria-label={label} onClick={() => onChange(!on)} />
  )
}

type SegmentsProps<Value extends string> = {
  label: string
  options: readonly (readonly [Value, string])[]
  value: Value
  onChange: (value: Value) => void
}

export function Segments<Value extends string>({ label, options, value, onChange }: SegmentsProps<Value>) {
  return (
    <div role="group" aria-label={label} className="segments">
      {options.map(([option, name]) => (
        <button type="button" key={option} aria-pressed={option === value} onClick={() => onChange(option)}>
          {name}
        </button>
      ))}
    </div>
  )
}

export type SignKind = "when" | "if" | "do" | "stop" | "gone"

export function Sign({ kind, icon: Icon, children }: { kind: SignKind; icon?: LucideIcon; children: ReactNode }) {
  return (
    <span className={`sign ${kind}`}>
      <span>
        {Icon && <Icon size={20} aria-hidden />}
        <span className="words">{children}</span>
      </span>
    </span>
  )
}

export function StepSign({ kind, step, after }: { kind: SignKind; step: Action; after?: string }) {
  const text = useText()
  return (
    <Sign kind={kind} icon={stepIcon(step)}>
      {describeStep(step, text)}
      {after}
    </Sign>
  )
}

export const Line = () => <span className="line" aria-hidden />

export const Keys = ({ names }: { names: string[] }) => (
  <span className="keys">
    {names.map((name) => (
      <kbd key={name}>{name}</kbd>
    ))}
  </span>
)

type DialogProps = { title: string; hint?: string; onClose: () => void; children: ReactNode }

/** Open for as long as it is on the page. */
export function Dialog({ title, hint, onClose, children }: DialogProps) {
  const dialog = useRef<HTMLDialogElement>(null)
  const text = useText()
  useEffect(() => dialog.current?.showModal(), [])

  return (
    <dialog ref={dialog} onClose={onClose} aria-labelledby="dialog-title">
      <header>
        <h2 id="dialog-title">{title}</h2>
        <IconButton icon={X} label={text.close} onClick={onClose} />
      </header>
      {hint && <p>{hint}</p>}
      {children}
    </dialog>
  )
}

type ConfirmProps = { title: string; hint: string; action: string; onConfirm: () => void; onClose: () => void }

export function Confirm({ title, hint, action, onConfirm, onClose }: ConfirmProps) {
  const text = useText()
  return (
    <Dialog title={title} hint={hint} onClose={onClose}>
      <footer>
        <Button onClick={onClose}>{text.cancel}</Button>
        <Button
          look="danger"
          onClick={() => {
            onConfirm()
            onClose()
          }}
        >
          {action}
        </Button>
      </footer>
    </Dialog>
  )
}
