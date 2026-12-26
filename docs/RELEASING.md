# Merilis GulaPilot

Rilis dibuat oleh [`release.yml`](../.github/workflows/release.yml) saat tag `vX.Y.Z` dikirim. Hasilnya berupa **draf**, jadi belum terlihat siapa pun sampai Anda menerbitkannya.

## Langkah

1. Ubah `version` di `src-tauri/Cargo.toml`. Hanya di situ nomor versinya ditulis.
2. Perbarui lockfile dengan `cargo check` di `src-tauri`, lalu commit dan push ke `main`.
3. Tunggu CI hijau, lalu kirim tagnya:

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

4. Buka draf di halaman Releases, unduh installernya, lalu coba di komputer sungguhan.
5. Rapikan catatan rilisnya, lalu klik **Publish release**.

Tag yang tidak sama dengan versi di `Cargo.toml` ditolak. Installer di draf adalah file yang sama dengan yang sudah dipasang, dinaikkan versinya, dan dicopot oleh CI.

## Diperiksa dengan tangan

CI tidak bisa menguji semuanya. Sebelum menerbitkan, coba:

- [ ] Pasang di atas versi sebelumnya. Makro dan "Jalan saat Windows menyala" harus tetap ada.
- [ ] Nyalakan ulang komputer. GulaPilot harus menunggu di tray.
- [ ] Jalankan makro yang mengetik, memakai pintasan, dan menata jendela.
- [ ] Impor file dari GulaMacro, lalu impor file ekspor GulaPilot di GulaMacro.
- [ ] Kunci layar, tidurkan komputer, dan colok flashdisk.
- [ ] Di laptop: pemicu baterai dan pengisi daya.

## Tanda tangan

Installernya belum ditandatangani, jadi Windows SmartScreen menampilkan peringatan sampai cukup banyak orang memakainya. Menghilangkannya butuh sertifikat penandatanganan kode. [SignPath Foundation](https://signpath.org) memberikannya gratis untuk proyek open source yang memenuhi syarat.

Tanpa sertifikat, pengguna tetap bisa memeriksa asal file:

```powershell
gh attestation verify GulaPilot_0.1.0_x64-setup.exe --repo Yunnie-pin/GulaPilot
```
