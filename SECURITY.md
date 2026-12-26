# Keamanan

Laporkan celah keamanan lewat [formulir pribadi GitHub](https://github.com/Yunnie-pin/GulaPilot/security/advisories/new), bukan lewat issue. Sertakan cara mengulanginya dan apa yang bisa dilakukan penyerang.

Hanya rilis terbaru yang mendapat perbaikan.

## Yang dijaga GulaPilot

- Makro dari luar masuk dalam keadaan mati, dan langkah berisikonya harus dibaca dulu sebelum disimpan.
- Nama file dan isi variabel tidak bisa menambah perintah lain ke aksi Jalankan perintah.
- Riwayat dan pesan gagal dari aksi HTTP tidak memuat alamat, header, atau isi kiriman.
- GulaPilot berjalan tanpa hak admin dan tidak mengirim data apa pun selain lewat makro yang Anda buat.

## Yang tidak dijaga

- **Makro yang Anda nyalakan sendiri.** Makro bisa melakukan apa pun yang bisa dilakukan akun Windows Anda.
- **Kata sandi di dalam makro.** Alamat, header, dan variabel disimpan sebagai teks biasa di `%APPDATA%`, dan ikut di file ekspor.
- **Program lain di akun yang sama.** Program itu bisa membaca dan mengubah file makro.
