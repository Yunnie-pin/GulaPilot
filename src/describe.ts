import type { MacroView, Params, Progress, Step } from "./macros"

const PLACES: Params = { "{downloads}": "Downloads", "{documents}": "Dokumen" }
const DAYS: Params = { MON: "Sen", TUE: "Sel", WED: "Rab", THU: "Kam", FRI: "Jum", SAT: "Sab", SUN: "Min" }

const place = (path = "") => PLACES[path] ?? path
const level = ({ op, percent }: Params) => `Baterai di ${op === "above" ? "atas" : "bawah"} ${percent}%`

const STEPS: Record<string, (params: Params) => string> = {
  hotkey: ({ keys = "" }) => keys.replaceAll("+", " + "),
  file_added: ({ folder, pattern }) => `${pattern || "File"} baru di ${place(folder)}`,
  battery_level: level,
  charging_state: ({ state }) => (state === "charging" ? "Sedang diisi" : "Tidak diisi"),
  day_of_week: ({ days = "" }) =>
    days === "MON,TUE,WED,THU,FRI" ? "Senin–Jumat" : days.split(",").map((day) => DAYS[day] ?? day).join(", "),
  time_range: ({ from, to }) => `${from}–${to}`,
  variable: ({ name }) => `Variabel ${name}`,
  open: ({ target = "" }) => (target === "vscode://" ? "Buka VS Code" : `Buka ${target.replace("https://", "")}`),
  move_file: ({ to }) => `Pindah ke ${place(to)}`,
  arrange_windows: () => "Atur jendela",
  notify: () => "Tampilkan notifikasi",
  delay: ({ millis }) => `Tunggu ${Number(millis) / 1000} detik`,
  set_variable: ({ name }) => `Isi ${name}`,
  increment_variable: ({ name }) => `Tambah ${name}`,
  if: () => "Jika",
}

export const describeStep = ({ type, params = {} }: Step) => STEPS[type]?.(params) ?? type

const describeResult = (result: Progress) => {
  switch (result.state) {
    case "running":
      return "Sedang berjalan"
    case "completed":
      return "Terakhir berhasil"
    case "stopped":
      return "Dihentikan"
    case "busy":
      return "Masih berjalan"
    case "skipped":
      return "Dilewati, syaratnya belum terpenuhi"
    case "failed":
      return result.reason
  }
}

export const describeStatus = ({ enabled, result, problem }: MacroView) =>
  problem ?? (result ? describeResult(result) : enabled ? "Menunggu" : "Mati")
