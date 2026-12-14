<div align="center">

# CBT — Computer Based Test

**Platform ujian berbasis komputer yang sederhana, cepat, dan siap digunakan di jaringan lokal.**

<p>
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/Axum-5C2D91?style=for-the-badge" alt="Axum">
  <img src="https://img.shields.io/badge/SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite">
  <img src="https://img.shields.io/badge/Bootstrap-7952B3?style=for-the-badge&logo=bootstrap&logoColor=white" alt="Bootstrap">
  <img src="https://img.shields.io/badge/Ollama-000000?style=for-the-badge" alt="Ollama">
</p>

Aplikasi CBT buatan Kelompok 5 untuk memenuhi mata kuliah Rekayasa Perangkat Lunak.

[Unduh untuk Windows](#-unduh-untuk-windows) · [Fitur](#-fitur-utama) · [Cara Menjalankan](#-cara-menjalankan) · [Pengujian](#-pengujian)

</div>

---

## Tentang Proyek

**CBT** membantu pengawas membuat paket ujian, mengelola soal, memulai sesi, memantau peserta secara langsung, dan meninjau hasil melalui satu aplikasi.

Berjalan pada server lokal dengan basis data SQLite, sehingga ujian dapat dilaksanakan melalui jaringan LAN tanpa kebutuhan layanan cloud. Penilaian jawaban isian dan uraian dapat dibantu oleh model AI lokal melalui Ollama.

## Fitur Utama

| Pengawas | Peserta | Sistem |
|---|---|---|
| Dashboard dan ringkasan sesi | Login dengan kode sesi | Penyimpanan SQLite lokal |
| CRUD paket serta bank soal | Navigasi dan timer ujian | Sinkronisasi monitor sesi |
| Import soal dari DOCX | Autosave jawaban | Pelacakan pelanggaran |
| Monitor peserta real-time | Halaman hasil ujian | Penilaian otomatis PG |
| QR code dan kode sesi | Hasil dan kunci jawaban sesuai paket | Penilaian isian/uraian berbantuan AI lokal |
| Rekap, koreksi, dan analisis nilai | Peringatan dari pengawas | Jalur reset password |

### Jenis Soal yang Didukung

- Pilihan Ganda
- Pilihan Ganda Kompleks
- Benar / Salah
- Isian Singkat
- Uraian

## Unduh untuk Windows

Installer Windows versi 64-bit sudah dilengkapi aplikasi, aset statis, runtime Ollama, dan model `qwen2.5:3b`.

> [Unduh CBT-Setup-x64](https://www.mediafire.com/file/jjwghurvnjnhmzj/CBT-Setup-x64.rar/file)

Setelah instalasi:

1. Jalankan CBT dari Start Menu atau desktop.
2. Buka `http://localhost:8080`.
3. Masuk dengan akun awal:

```text
Username: admin
Password: admin123
```

**Segera ubah password awal melalui halaman profil pengawas.**

## Cara Menjalankan

### Persyaratan

- Rust edition 2021
- Windows 64-bit untuk instalasi paket
- Cargo dan Rust toolchain
- Ollama opsional untuk penilaian jawaban isian/uraian

### Jalankan dari Source

```bash
git clone https://github.com/howareme/CBT-by-Kelompok-5.git
cd CBT-by-Kelompok-5
cargo run
```

Buka aplikasi di `http://localhost:8080`.

Pada mode pengembangan, basis data disimpan di:

```text
data/cbt.db
```

### Aktifkan Penilaian AI

Penilaian AI dapat menggunakan Ollama yang berjalan di komputer atau layanan Ollama di URL lain.

```bash
ollama pull qwen2.5:3b
```

Opsi konfigurasi lingkungan:

| Variabel | Fungsi |
|---|---|
| `CBT_AI_OLLAMA_URL` | URL endpoint Ollama |
| `CBT_AI_OLLAMA_MODEL` | Nama model Ollama |

Jawaban model bersifat sebagai **saran** dan tetap memerlukan persetujuan atau koreksi pengawas.

## Alur Penggunaan Singkat

```text
Pengawas login
     │
     ├── Membuat/mengedit paket ujian
     ├── Menambah soal atau import DOCX
     └── Memulai sesi & menampilkan QR
              │
              ▼
Peserta masuk menggunakan kode sesi
     │
     ├── Mengonfirmasi ujian
     ├── Menjawab dengan timer aktif
     └── Mengumpulkan jawaban
              │
              ▼
Pengawas memantau, merekap, mengoreksi, dan menganalisis hasil
```

## Jaringan LAN

Server mendengarkan pada `0.0.0.0:8080`, sehingga peserta pada jaringan yang sama dapat mengakses aplikasi melalui alamat LAN komputer pengawas.

Pastikan Windows Firewall mengizinkan CBT pada jaringan **Private/Trusted**.

Contoh alamat yang dibagikan:

```text
http://192.168.1.10:8080
```

**Gunakan hanya pada jaringan yang dapat dipercaya.**

## Struktur Direktori

```text
src/
├── ai.rs           # Integrasi penilaian AI melalui Ollama
├── db/             # Migrasi dan operasi SQLite
├── middleware/     # Autentikasi dan sesi
├── models/         # Model data aplikasi
└── routes/         # Routing pengawas dan peserta

static/             # CSS, JavaScript, gambar, dan vendor aset
migrations/         # Migrasi basis data
scripts/            # Script build dan utilitas
installer/          # Konfigurasi installer Windows
```

## Pengujian

Panduan pengujian black-box tersedia di [`BLACK_BOX_TESTING.md`](./BLACK_BOX_TESTING.md).

Jalankan pengujian aplikasi menggunakan data uji dan jangan gunakan database ujian yang berisi data peserta asli.

Untuk build aplikasi:

```bash
cargo build --release
```

Untuk membangun installer Windows, lihat panduan di [`installer/README.md`](./installer/README.md).

## Lisensi dan Pihak Ketiga

Model `qwen2.5:3b` yang dibundel melalui Ollama menggunakan **Qwen Research License Agreement** dan diperuntukkan untuk penggunaan serta redistribusi non-komersial. Periksa lisensi resmi Alibaba Cloud sebelum penggunaan komersial.

Ollama dilisensikan di bawah MIT License. Rincian penyusunan installer tersedia pada [`scripts/build-windows-installer.ps1`](./scripts/build-windows-installer.ps1).

---

<div align="center">

Dikembangkan untuk pembelajaran dan pengujian aplikasi CBT.

</div>
