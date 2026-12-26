# Berkontribusi

Laporan bug, ide, dan pull request diterima dengan senang hati. Untuk perubahan besar, buka issue dulu supaya arahnya disepakati sebelum dikerjakan.

Laporkan masalah keamanan [secara pribadi](SECURITY.md), bukan lewat issue.

## Membuat perubahan

Siapkan proyeknya seperti di [README](README.md#pengembangan), lalu periksa:

```powershell
npm test
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- Tambahkan tes untuk perilaku yang ditambah atau diperbaiki.
- Teks tampilan ada di `src/text.ts`, dan teks dari mesin memakai `say!`. Tulis dalam bahasa Indonesia dan Inggris.
- Kalau maknanya sama dengan GulaMacro, pakai nama jenis dan isian yang sama supaya makro tetap bisa dipindah.
- Aksi yang bisa merugikan orang harus ditandai di `src/logic/review.ts`.
- Hindari dependensi baru kecuali menghemat banyak kode.

`cargo test` memindahkan satu file sementara ke Recycle Bin, lalu menghapusnya lagi.

## Menguji installer

`scripts/check-installer.ps1` memasang, menaikkan versi, lalu mencopot GulaPilot. Skrip ini menolak berjalan kalau GulaPilot sudah terpasang atau punya data di akun itu.

Dengan berkontribusi, Anda setuju karya Anda dirilis dengan lisensi [GPLv3](LICENSE).
