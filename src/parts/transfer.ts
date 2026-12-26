import { open, save } from "@tauri-apps/plugin-dialog"
import { readExport, writeExport } from "../api"
import { fileName } from "../logic/review"
import { useApp } from "./app"

const filters = [{ name: "GulaPilot, GulaMacro", extensions: ["json"] }]

const lastPart = (path: string) => path.split(/[\\/]/).at(-1) ?? path

export function useTransfer() {
  const { go, attempt } = useApp()

  const importMacros = async () => {
    const path = await open({ filters })
    if (path) await attempt(readExport(path).then((macros) => go({ screen: "import", file: lastPart(path), macros })))
  }
  /** Exports the macros with these ids, or all of them. Returns the name of the file. */
  const exportMacros = async (name: string, ids?: string[]) => {
    const path = await save({ filters, defaultPath: fileName(name) })
    return path && (await attempt(writeExport(path, ids))) ? lastPart(path) : undefined
  }
  return { importMacros, exportMacros }
}
