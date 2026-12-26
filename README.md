# GulaPilot

Otomasi untuk Windows: saat sesuatu terjadi dan syaratnya terpenuhi, GulaPilot menjalankan aksi yang Anda pilih. Saudara desktop dari [GulaMacro](https://github.com/Yunnie-pin/GulaMacro).

> Tahap 2, mesin dan penyimpanan. Makro sudah bisa berjalan, tetapi mengubahnya masih lewat file JSON. Editornya menyusul di tahap 3.

## Contoh makro

Ketiganya mati saat pertama dibuka. Nyalakan dari jendelanya.

| Makro | Ketika | Kalau | Lakukan |
|---|---|---|---|
| Rapikan unduhan | PDF baru di Downloads | | Pindah ke Dokumen |
| Mode kerja | `Ctrl + Alt + K` | Senin sampai Jumat | Buka VS Code dan GitHub, lalu tata berdampingan |
| Hemat baterai | Baterai di bawah 20% | | Tampilkan notifikasi |

## Format makro

Makro disimpan di `%APPDATA%\io.github.yunniepin.gulapilot\macros.json`, dengan struktur yang sama seperti GulaMacro. File dibaca saat GulaPilot dimulai, jadi keluar dulu sebelum mengubahnya. File yang rusak disimpan sebagai `macros.json.corrupt`.

| Bagian | Sama dengan GulaMacro | Khusus komputer |
|---|---|---|
| Pemicu | `battery_level` | `hotkey` (`keys`), `file_added` (`folder`, `pattern`) |
| Syarat | `day_of_week`, `time_range`, `battery_level`, `charging_state`, `variable` | |
| Aksi | `notify`, `delay`, `set_variable`, `increment_variable`, `if` | `open` (`target`), `move_file` (`file`, `to`), `arrange_windows` (`left`, `right`, `percent`) |

Teks dalam kurung kurawal diganti dengan isinya: `{downloads}`, `{documents}`, `{browser}`, `{trigger.path}`, `{trigger.name}`, `{trigger.percent}`, dan nama variabel.

## Yang dijaga

- File bernama sama tidak ditimpa, tetapi diberi nomor: `laporan (2).pdf`.
- Unduhan baru dipindah setelah selesai ditulis.
- Syarat yang tidak bisa diperiksa dianggap tidak terpenuhi, jadi makro tidak berjalan karena tebakan.
- Makro yang berjalan lebih dari 100 kali dalam satu menit ditahan.
- Berjalan tanpa hak admin dan hanya mendengar pintasan yang didaftarkan.

## Pengembangan

Butuh [Rust](https://rustup.rs), Node.js, dan Visual Studio C++ Build Tools dengan Windows 11 SDK.

```powershell
npm install
npm run tauri dev
```

| Perintah | Kegunaan |
|---|---|
| `npm run tauri build -- --no-bundle` | Build rilis ke `src-tauri/target/release/gulapilot.exe` |
| `cargo test` di `src-tauri` | Menjalankan tes |
| `cargo clippy --all-targets -- -D warnings` di `src-tauri` | Memeriksa kode |

## Lisensi

[GPLv3](LICENSE)
