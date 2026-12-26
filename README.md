# GulaPilot

Otomasi untuk Windows: saat sesuatu terjadi dan syaratnya terpenuhi, GulaPilot menjalankan aksi yang Anda pilih. Saudara desktop dari [GulaMacro](https://github.com/Yunnie-pin/GulaMacro).

> Tahap 1, uji dasar. Baru ada satu makro bawaan: `Ctrl + Alt + K` membuka Kalkulator.

## Yang sudah ada

- Menunggu di tray tanpa jendela. Jendela dimuat hanya saat dibuka, dan menutupnya tidak menghentikan aplikasi.
- Klik ikon tray untuk membuka jendela, klik kanan untuk **Buka GulaPilot** dan **Keluar**.
- Memberi tahu kalau pintasannya sudah dipakai aplikasi lain.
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
