# GulaPilot

Otomasi untuk Windows: saat sesuatu terjadi dan syaratnya terpenuhi, GulaPilot menjalankan aksi yang Anda pilih. Saudara desktop dari [GulaMacro](https://github.com/Yunnie-pin/GulaMacro).

> Rilis pertama sedang disiapkan. Sampai saat itu, [buat sendiri programnya](#pengembangan).

## Pasang

1. Unduh `GulaPilot_…_x64-setup.exe` dari halaman [Releases](https://github.com/Yunnie-pin/GulaPilot/releases).
2. Buka filenya. Installernya belum ditandatangani, jadi Windows mungkin menampilkan peringatan: pilih **More info**, lalu **Run anyway**.
3. Untuk memperbarui, pasang versi baru di atas versi lama. Makro dan pengaturan tetap ada.

Butuh Windows 10 atau 11 64-bit, tanpa hak admin. Saat dicopot, makro tetap disimpan kecuali Anda mencentang pilihan untuk menghapusnya.

## Contoh makro

Saat pertama dibuka, pilih salah satu contoh, ubah seperlunya, lalu simpan. Makro berjalan setelah disimpan.

| Makro | Ketika | Kalau | Lakukan |
|---|---|---|---|
| Rapikan unduhan | PDF baru di Downloads | | Pindah ke Dokumen |
| Mode kerja | `Ctrl + Alt + K` | Senin sampai Jumat | Buka VS Code dan GitHub, lalu tata berdampingan |
| Hemat baterai | Baterai di bawah 20% | | Tampilkan notifikasi |

## Tampilan

- **Makro:** nyalakan, cari, duplikat, ekspor, atau hapus.
- **Editor:** susun langkah dengan geser atau tombol panah, urungkan dengan `Ctrl + Z`, simpan dengan `Ctrl + S`, dan coba sebelum disimpan.
- **Impor:** periksa setiap makro dari luar sebelum disimpan. Langkah berisiko berwarna merah, dan semuanya masuk dalam keadaan mati.
- **Riwayat:** 500 catatan terakhir, lengkap dengan sebabnya kalau gagal atau dilewati.
- **Variabel:** catatan kecil yang dipakai bersama oleh semua makro.
- **Pengaturan:** jalan saat Windows menyala, jeda saat layar penuh, cadangan makro, bahasa Indonesia atau Inggris, dan mode gelap.

`Ctrl + Alt + Esc` menghentikan makro yang sedang berjalan, dari aplikasi mana pun.

## Format makro

Makro disimpan di `%APPDATA%\io.github.yunniepin.gulapilot\macros.json`, dengan struktur yang sama seperti GulaMacro. File dibaca saat GulaPilot dimulai, jadi keluar dulu sebelum mengubahnya. File yang rusak disimpan sebagai `macros.json.corrupt`.

File ekspor berbentuk `{"format": 1, "macros": [...]}` dan bisa dibaca oleh GulaMacro maupun GulaPilot. Langkah yang tidak ada di perangkat itu tetap disimpan, tetapi tidak bisa dijalankan.

### Sama dengan GulaMacro

| Bagian | Jenis |
|---|---|
| Pemicu | `time`, `boot`, `battery_level`, `charging` |
| Syarat | `day_of_week`, `time_range`, `battery_level`, `charging_state`, `variable` |
| Aksi | `notify`, `delay`, `set_variable`, `increment_variable`, `http_request`, `if` |

### Khusus komputer

| Bagian | Jenis | Isi |
|---|---|---|
| Pemicu | `hotkey` | `keys` |
| | `file_added` | `folder`, `pattern` |
| | `program` | `program`, `state` (`opened`, `closed`) |
| | `drive` | `state` (`connected`, `disconnected`) |
| Syarat | `program_active` | `program` |
| Aksi | `open` | `target` |
| | `close_program` | `program` |
| | `arrange_windows` | `left`, `right`, `percent`, `layout` (`columns`, `rows`, `full`) |
| | `move_file`, `copy_file` | `file`, `to` |
| | `rename_file` | `file`, `name` |
| | `trash_file` | `file` |
| | `type_text`, `set_clipboard` | `text` |
| | `press_keys` | `keys` |
| | `set_volume` | `percent` |
| | `lock_screen`, `sleep` | |
| | `run_command` | `command` |

Teks dalam kurung kurawal diganti dengan isinya: `{downloads}`, `{documents}`, `{browser}`, `{trigger.path}`, `{trigger.name}`, `{trigger.percent}`, dan nama variabel. Di alamat pakai `{url:nama}`, dan di dalam JSON pakai `{json:nama}`.

## Yang dijaga

- File bernama sama tidak ditimpa, tetapi diberi nomor: `laporan (2).pdf`.
- Unduhan baru dipindah setelah selesai ditulis.
- Syarat yang tidak bisa diperiksa dianggap tidak terpenuhi, jadi makro tidak berjalan karena tebakan.
- Nama file atau isi variabel yang memuat tanda seperti `&` atau `"` ditolak di dalam perintah, supaya tidak bisa menambah perintah lain.
- Permintaan HTTP hanya diulang kalau server pasti belum memprosesnya, dan catatannya tidak memuat alamat.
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
| `npm run tauri build` | Membuat program di `src-tauri/target/release` dan installernya di `bundle/nsis` |
| `npm test` | Menjalankan tes tampilan |
| `cargo test` di `src-tauri` | Menjalankan tes mesin |
| `cargo clippy --all-targets -- -D warnings` di `src-tauri` | Memeriksa kode |

Baca [CONTRIBUTING.md](CONTRIBUTING.md) sebelum mengirim perubahan, dan [docs/RELEASING.md](docs/RELEASING.md) untuk membuat rilis.

## Lisensi

[GPLv3](LICENSE)
