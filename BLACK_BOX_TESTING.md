# Checklist Black-Box Testing — CBT

Dokumen ini dipakai untuk menguji aplikasi melalui browser dan HTTP tanpa membaca atau mengubah database secara langsung. Jalankan pada lingkungan uji, bukan saat ujian sungguhan.

## Informasi pelaksanaan

- Tanggal / build:
- Penguji:
- Browser dan versi:
- Perangkat / OS:
- URL aplikasi (default `http://localhost:8080`):
- Salinan database uji dibuat: `[ ] Ya  [ ] Tidak`
- Akun pengawas uji:
- Hasil akhir: `[ ] Lulus  [ ] Ada bug  [ ] Terblokir`

### Persiapan dan aturan aman

1. Gunakan database uji atau salinan `data\cbt.db`. Jangan menguji fitur hapus pada data penting.
2. Siapkan satu paket berisi beberapa soal dari setiap jenis yang didukung: PG, Benar/Salah, PG Kompleks, Isian, dan Uraian.
3. Siapkan satu DOCX valid dengan soal PG, satu DOCX rusak/bukan DOCX, dan satu sesi ujian uji.
4. Catat waktu, URL, langkah terakhir, dan screenshot untuk setiap kegagalan. Gunakan NIM serta nama data uji, bukan data peserta sebenarnya.
5. Untuk setiap kasus, tandai status dan tulis ID kasus pada laporan bug.
6. Untuk pengujian AI, jalankan Ollama lokal dengan model `qwen2.5:3b` (default); endpoint/model dapat diubah lewat `CBT_AI_OLLAMA_URL` dan `CBT_AI_OLLAMA_MODEL`.

Status: `[ ] Lulus` `[ ] Gagal` `[ ] Terblokir` `[ ] Lewati`

## 1. Ketersediaan dan navigasi

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| APP-01 | P0 | Buka URL utama `/`. | Dialihkan ke halaman login pengawas tanpa error server. | `[Lulus]` | |
| APP-02 | P0 | Buka `/api/health`. | Mendapat respons JSON dengan status `ok`. | `[Lulus]` | |
| APP-03 | P1 | Buka halaman login, dashboard, dan halaman peserta di desktop serta layar ponsel. | Konten terbaca, tombol/form bisa digunakan, tidak ada elemen utama tertutup atau keluar layar. | `[ ]` | |
| APP-04 | P1 | Buka aset CSS, Bootstrap, dan ikon yang dipakai halaman. | Aset termuat; tidak ada error 404 di Network/Console. | `[ ]` | |
| APP-05 | P1 | Gunakan tombol kembali/maju browser setelah login dan berpindah menu. | Navigasi tidak menampilkan halaman rusak atau membocorkan halaman terlindungi setelah logout. | `[ ]` | |

## 2. Login pengawas, sesi, dan pemulihan password

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| AUTH-01 | P0 | Pada database baru, login dengan akun awal `admin` / `admin123`. | Login berhasil dan masuk ke dashboard. | `[ ]` | |
| AUTH-02 | P0 | Login dengan password salah atau username yang tidak ada. | Login ditolak dengan pesan yang jelas; tidak membuat sesi login. | `[ ]` | |
| AUTH-03 | P1 | Kirim login dengan field kosong (termasuk dengan menghapus atribut validasi browser). | Login ditolak; aplikasi tidak crash atau membuat sesi. | `[ ]` | |
| AUTH-04 | P0 | Buka URL dashboard/menu pengawas langsung dalam jendela tanpa login. | Dialihkan ke halaman login pengawas. | `[ ]` | |
| AUTH-05 | P0 | Klik Keluar, lalu gunakan tombol Back dan coba buka URL dashboard. | Cookie pengawas terhapus; halaman terlindungi tidak dapat digunakan tanpa login kembali. | `[ ]` | |
| AUTH-06 | P1 | Buka menu “Lupa password?”, masukkan username dan kode reset salah. | Password tidak berubah; pesan penolakan ditampilkan. | `[ ]` | |
| AUTH-07 | P1 | Masukkan username dan kode reset yang benar, kemudian password baru kurang dari 8 karakter. | Password tidak berubah dan syarat minimum disampaikan. | `[ ]` | |
| AUTH-08 | P1 | Masukkan password baru dan konfirmasi yang berbeda. | Password tidak berubah dan mismatch ditampilkan. | `[ ]` | |
| AUTH-09 | P0 | Reset password dengan kode benar, password valid dan konfirmasi sama; login dengan password baru. | Password baru tersimpan, login lama ditolak, kode reset lama tidak bisa dipakai kembali. | `[ ]` | |
| AUTH-10 | P1 | Coba gunakan token reset yang sudah dipakai atau token yang diubah. | Reset ditolak dan tidak mengubah password. | `[ ]` | |

## 3. Dashboard dan profil pengawas

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| PROF-01 | P1 | Buka dashboard saat belum ada paket atau sesi. | Angka nol dan tampilan kosong informatif; halaman tetap berfungsi. | `[ ]` | |
| PROF-02 | P1 | Buat paket, sesi, dan peserta; bandingkan ringkasan dashboard dengan data yang dibuat. | Total paket, total soal, sesi aktif, dan riwayat sesi sesuai. | `[ ]` | |
| PROF-03 | P1 | Buka Profil dan periksa nama, username, serta kode reset. | Informasi akun sesuai dengan akun yang sedang login. | `[ ]` | |
| PROF-04 | P1 | Ganti password menggunakan password lama yang salah. | Perubahan ditolak dan password lama tetap berlaku. | `[ ]` | |
| PROF-05 | P0 | Ganti password dengan password lama benar, password baru valid, dan konfirmasi cocok. | Pesan berhasil; password baru dapat dipakai untuk login setelah logout. | `[ ]` | |
| PROF-06 | P1 | Generate ulang kode reset. Coba kode baru lalu kode lama pada alur reset. | Kode baru ditampilkan dan dapat digunakan; kode lama ditolak. | `[ ]` | |

## 4. Paket ujian

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| PAK-01 | P0 | Buat paket dengan judul, mata kuliah, durasi 1 menit, dan opsi default. | Paket muncul di daftar; metadata benar; jumlah soal awal nol. | `[ ]` | |
| PAK-02 | P1 | Buat paket dengan durasi kosong, nol, atau negatif dengan mengirim form tanpa validasi browser. | Paket ditolak dengan pesan; tidak ada data parsial. | `[ ]` | |
| PAK-03 | P1 | Buat paket dengan judul atau mata kuliah hanya berisi spasi. | Paket ditolak sebagai field wajib. | `[ ]` | |
| PAK-04 | P1 | Buat paket dengan durasi batas atas UI (300 menit) dan periksa hasilnya. | Durasi 300 tersimpan dan ditampilkan konsisten. | `[ ]` | |
| PAK-05 | P1 | Aktifkan opsi acak soal dan tampilkan kunci, simpan paket. | Kedua opsi tersimpan dan indikatornya tampil di daftar paket. | `[ ]` | |
| PAK-06 | P1 | Edit judul, mata kuliah, durasi, serta aktif/nonaktifkan kedua opsi. | Perubahan tersimpan tanpa membuat duplikat paket; nilai checkbox mengikuti data baru. | `[ ]` | |
| PAK-07 | P1 | Klik tombol hapus pada paket yang belum dipakai sesi dan konfirmasi. | Paket dan soal terkait terhapus melalui POST; pesan sukses tampil dan paket hilang dari daftar. | `[ ]` | |
| PAK-08 | P0 | Coba hapus paket yang pernah dipakai sesi, termasuk dengan mengirim POST hapus langsung. | Tombol menjelaskan paket sudah dipakai; server menolak penghapusan dan mempertahankan riwayat sesi. | `[ ]` | |
| PAK-09 | P1 | Buat dua paket lalu buka bank soal masing-masing. | Soal dan jumlah soal tidak tercampur antar paket. | `[ ]` | |

## 5. Bank soal dan pengelolaan soal

### CRUD, validasi, dan batas

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| SOAL-01 | P0 | Buka Bank Soal saat belum ada paket dan saat paket belum berisi soal. | Tampil petunjuk yang sesuai; tidak terjadi error. | `[ ]` | |
| SOAL-02 | P0 | Tambahkan soal dengan teks kosong atau hanya spasi. | Soal ditolak dan pesan validasi ditampilkan. | `[ ]` | |
| SOAL-03 | P1 | Tambahkan PG dengan lebih dari lima opsi, pilih salah satu sebagai kunci, dan beri poin pecahan. | Semua opsi tersimpan dan hanya opsi yang dibuat pengawas tampil pada peserta. | `[ ]` | |
| SOAL-04 | P1 | Tambahkan PG dengan kurang dari dua opsi, kunci tidak valid, poin nol, negatif, atau di atas 999. | Data invalid ditolak; tidak ada soal setengah tersimpan. | `[ ]` | |
| SOAL-05 | P1 | Edit soal yang sudah ada, lalu batalkan tanpa menyimpan. | Perubahan tidak tersimpan saat dibatalkan. | `[ ]` | |
| SOAL-06 | P1 | Edit soal dan simpan perubahan teks/pilihan/kunci/poin. | Nilai baru tampil pada bank soal dan ujian; soal lama tidak menjadi duplikat. | `[ ]` | |
| SOAL-07 | P1 | Hapus soal setelah konfirmasi; lalu coba batalkan dialog hapus. | Soal hanya terhapus setelah konfirmasi; jumlah soal paket ikut diperbarui. | `[ ]` | |
| SOAL-08 | P1 | Masukkan teks soal/opsi berisi karakter `&`, `<`, `>`, kutip, dan aksara non-ASCII. | Teks tersimpan dan ditampilkan sebagai teks biasa, tidak merusak halaman atau HTML. | `[ ]` | |
| SOAL-09 | P1 | Tambahkan soal sampai batas paket 256; coba tambah satu lagi. | Maksimum 256 soal ditegakkan dan pengguna mendapat pesan yang jelas. | `[ ]` | |

### Jenis soal

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| TIPE-01 | P0 | Buat PG dengan jawaban benar dan salah, lalu jawab dari akun peserta uji. | Pilihan radio dapat dipilih, status “dijawab” berubah, dan jawaban tersimpan. | `[ ]` | |
| TIPE-02 | P1 | Buat Benar/Salah, jawab Benar dan Salah pada peserta berbeda. | Kedua pilihan dapat disimpan dan penilaian otomatis cocok dengan kunci. | `[ ]` | |
| TIPE-03 | P0 | Buat PG Kompleks dengan lebih dari lima opsi; centang beberapa jawaban benar tanpa mengisi kunci terpisah. | Semua opsi tampil; centang langsung menentukan kunci dan jawaban gabungan dinilai sesuai aturan PGK. | `[ ]` | |
| TIPE-04 | P1 | Pada PG Kompleks, pilih beberapa opsi lalu kosongkan semua pilihan. | Jawaban kosong menggantikan pilihan lama; verifikasi setelah submit/relogin. | `[ ]` | |
| TIPE-05 | P1 | Buat Isian dengan kunci teks; uji jawaban sama, beda kapital, dan jawaban salah. | AI memberi saran untuk tiap jawaban; skor baru memengaruhi nilai setelah disetujui pengawas. | `[ ]` | |
| TIPE-06 | P1 | Buat Isian tanpa kunci/rubrik. | Jawaban tersimpan; AI menandai keterbatasan acuan dengan jelas dan tetap meminta persetujuan pengawas. | `[ ]` | |
| TIPE-07 | P0 | Buat Uraian dengan rubrik, masukkan jawaban panjang, lalu pindah ke soal lain. | Jawaban tersimpan utuh (hingga batas aplikasi) dan menunggu koreksi manual. | `[ ]` | |
| TIPE-08 | P1 | Buka form tambah soal dan daftar pilihan jenis soal. | Menjodohkan dan Urutkan tidak tersedia; jenis lain tetap dapat dibuat dan dijawab. | `[ ]` | |
| TIPE-09 | P1 | Edit soal PG/PG Kompleks dengan opsi lebih dari lima, hapus satu opsi, lalu simpan. | Opsi tersimpan dan kunci tetap menunjuk pada jawaban yang benar; opsi lama tidak tertinggal. | `[ ]` | |

## 6. Template dan import DOCX

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| DOCX-01 | P1 | Unduh template PG dan buka di aplikasi pengolah dokumen. | File DOCX valid dan isi/contohnya terbaca. | `[ ]` | |
| DOCX-02 | P1 | Unduh template lengkap. | File DOCX valid, berisi contoh PG, PGK, Benar/Salah, Isian, dan Uraian beserta format kuncinya. | `[ ]` | |
| DOCX-03 | P0 | Import template lengkap, tinjau preview, lalu simpan. | Semua jenis soal terdeteksi dan tersimpan dengan kunci/rubrik serta opsi yang tepat. | `[ ]` | |
| DOCX-04 | P1 | Import soal PG/PGK dengan opsi lebih dari lima, termasuk label `F` dan `AA`. | Semua opsi dan kunci tetap benar di preview serta tampilan peserta. | `[ ]` | |
| DOCX-05 | P0 | Upload file bukan DOCX, DOCX rusak, file tanpa `document.xml`, dan file kosong. | Import ditolak dengan pesan; tidak ada soal parsial yang tersimpan. | `[ ]` | |
| DOCX-06 | P1 | Preview lalu ubah poin pada tiap soal, simpan, dan periksa bank soal. | Hanya soal valid yang disimpan; poin setiap soal sesuai input; jumlah paket diperbarui. | `[ ]` | |
| DOCX-07 | P1 | Import DOCX dengan opsi kurang atau kunci invalid. | Preview memberi peringatan; soal invalid tidak tersimpan diam-diam. | `[ ]` | |
| DOCX-08 | P1 | Import saat paket mendekati batas 256 soal. | Import dibatasi pada slot yang tersedia; jumlah akhir tidak melebihi 256. | `[ ]` | |
| DOCX-09 | P1 | Import soal berpenanda `[BS]`, `[ISIAN]`, `[URAIAN]`, `[PGK]`, dan satu soal lama tanpa penanda jenis. | Jenis bertanda diproses sesuai formatnya; soal tanpa penanda tetap dibaca sebagai PG. | `[ ]` | |

## 7. Pembuatan sesi dan QR

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| SESI-01 | P0 | Buat sesi dari paket yang memiliki soal. | Sesi berstatus aktif, mendapat kode unik, lalu membuka monitor sesi yang benar. | `[ ]` | |
| SESI-02 | P0 | Coba mulai sesi dari paket tanpa soal. | Sesi tidak dibuat dan pesan alasan ditampilkan. | `[ ]` | |
| SESI-03 | P1 | Buka riwayat sesi dan dashboard setelah membuat beberapa sesi. | Sesi terbaru, status, jumlah peserta, dan tautan tindakan sesuai. | `[ ]` | |
| SESI-04 | P0 | Buka layar QR dari monitor dan dari menu sesi; scan dengan ponsel pada jaringan yang sama. | QR mengarah ke login peserta dengan kode sesi yang benar; kode manual juga terlihat. | `[ ]` | |
| SESI-05 | P1 | Cetak halaman QR dan gunakan tombol salin tautan. | Hasil cetak tetap terbaca; tautan tersalin utuh dan dapat dibuka dari perangkat yang sesuai. | `[ ]` | |
| SESI-06 | P1 | Coba buka monitor/QR dengan `id_sesi` yang tidak ada atau milik pengawas lain. | Data tidak ditampilkan; pengguna menerima penolakan/halaman aman. | `[ ]` | |

## 8. Login peserta dan pengerjaan ujian

### Masuk, mulai, lanjutkan, dan navigasi

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| PES-01 | P0 | Login dengan kode sesi aktif, NIM, dan nama baru. | Peserta dibuat dan diarahkan ke konfirmasi ujian yang tepat. | `[ ]` | |
| PES-02 | P0 | Login dengan kode salah, kode sesi selesai, atau field kosong. | Login ditolak; peserta tidak dibuat untuk sesi yang tidak aktif. | `[ ]` | |
| PES-03 | P1 | Login ulang dengan NIM yang sama pada sesi sama. | Peserta lama ditemukan; tidak dibuat baris peserta duplikat. | `[ ]` | |
| PES-04 | P1 | Gunakan NIM yang sama pada sesi berbeda. | Kedua identitas sesi tetap terpisah dan tidak saling menimpa jawaban/hasil. | `[ ]` | |
| PES-05 | P0 | Periksa halaman konfirmasi sebelum mulai. | Nama, NIM, ujian, mata kuliah, durasi, dan peringatan tampil sesuai data. | `[ ]` | |
| PES-06 | P0 | Mulai ujian dari status belum mulai. | Status menjadi mengerjakan, timer mulai dari durasi paket, dan soal pertama tampil. | `[ ]` | |
| PES-07 | P0 | Navigasi dengan Sebelumnya/Berikutnya dan nomor soal. | Panel serta nomor aktif cocok; batas soal pertama/terakhir tidak menyebabkan error. | `[ ]` | |
| PES-08 | P1 | Buat paket dengan opsi acak, lalu login beberapa peserta. | Semua soal tampil tepat sekali; urutan konsisten untuk peserta yang sama saat lanjut ujian. | `[ ]` | |
| PES-09 | P1 | Matikan opsi acak dan bandingkan urutan dengan bank soal. | Urutan soal mengikuti urutan yang diharapkan dan tidak berubah saat navigasi. | `[ ]` | |

### Penyimpanan jawaban, pengumpulan, dan hasil

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| PES-10 | P0 | Jawab soal, tunggu respons jaringan, lalu pindah soal dan kembali. | Jawaban dan indikator “dijawab” tetap benar. | `[ ]` | |
| PES-11 | P0 | Ubah jawaban pada soal yang sama beberapa kali dengan cepat. | Nilai memakai jawaban terakhir; tidak terjadi nilai ganda atau jawaban lama menimpa yang baru. | `[ ]` | |
| PES-12 | P0 | Refresh/tutup lalu login kembali sebagai peserta yang sama. | Sesuai kebijakan pelanggaran, peserta dapat lanjut dari data yang tersimpan; jawaban sebelumnya tidak hilang. | `[ ]` | |
| PES-13 | P0 | Klik kumpulkan pada soal terakhir; konfirmasi pengumpulan. | Submit berhasil, hasil tersimpan satu kali, lalu peserta pindah ke halaman hasil (bukan kembali ke soal pertama). | `[ ]` | |
| PES-14 | P0 | Submit segera setelah mengubah jawaban terakhir. | Jawaban terakhir tersimpan sebelum finalisasi dan digunakan pada nilai akhir. | `[ ]` | |
| PES-15 | P1 | Submit dengan sejumlah soal belum dijawab. | Pesan jumlah soal kosong akurat; peserta tetap dapat memilih lanjut mengumpulkan atau kembali. | `[ ]` | |
| PES-16 | P0 | Klik tombol konfirmasi berkali-kali dengan cepat atau kirim submit ulang setelah selesai. | Tidak membuat hasil ganda; peserta tetap diarahkan ke satu hasil final. | `[ ]` | |
| PES-17 | P0 | Putuskan jaringan saat submit, lalu pulihkan dan tekan coba lagi. | Pesan kegagalan muncul; peserta tidak dianggap selesai sebelum server berhasil; percobaan ulang tidak menghapus jawaban. | `[ ]` | |
| PES-18 | P0 | Biarkan timer mendekati nol hingga waktu habis. | Ujian otomatis dikumpulkan satu kali; hasil tersedia dan status peserta selesai. | `[ ]` | |
| PES-19 | P1 | Coba buka `/peserta/hasil` sebelum submit. | Tidak menampilkan hasil palsu; peserta tetap berada pada alur ujian yang dapat dilanjutkan. | `[ ]` | |
| PES-20 | P0 | Buka hasil setelah submit; periksa benar/total, poin, nilai, durasi, status pelanggaran, dan penilaian tertunda. | Nilai sesuai jawaban dan rincian sesi; tidak kembali ke halaman ujian. | `[ ]` | |
| PES-21 | P1 | Uji opsi “tampilkan kunci” aktif dan nonaktif dengan peserta uji. | Kunci hanya ditampilkan sesuai pengaturan paket dan tidak muncul sebelum waktu yang diizinkan. | `[ ]` | |
| PES-22 | P1 | Logout peserta dari halaman hasil lalu tekan Back. | Sesi peserta terhapus; halaman terlindungi tidak dapat dipakai tanpa login kembali. | `[ ]` | |

## 9. Pengawasan sesi dan pelanggaran

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| MON-01 | P0 | Biarkan monitor terbuka lalu login peserta dari browser/perangkat lain. | Daftar atau jumlah peserta diperbarui otomatis tanpa reload manual yang merusak monitor. | `[ ]` | |
| MON-02 | P0 | Peserta menjawab soal; amati jumlah jawaban pada monitor. | Jumlah berubah sesuai jawaban yang tersimpan, bukan hanya jawaban yang dipilih lokal. | `[ ]` | |
| MON-03 | P0 | Peserta menyelesaikan ujian; amati monitor dan ringkasan. | Status berubah menjadi selesai dan total selesai bertambah. | `[ ]` | |
| MON-04 | P0 | Dari monitor kirim peringatan kuning dan catatan kepada peserta. | Request tersimpan; peserta melihat catatan, status monitor berubah, dan notifikasi tampil. | `[ ]` | |
| MON-05 | P1 | Ubah tingkat peringatan kuning → merah → hijau; uji dengan dan tanpa catatan. | Ketiga tingkat dapat dipilih; status dan catatan peserta/monitor konsisten, riwayat tetap tercatat. | `[ ]` | |
| MON-06 | P0 | Pada sesi uji terpisah, peserta berpindah tab saat ujian berlangsung. | Pelanggaran tercatat, status peserta menjadi terpental sesuai kebijakan, dan monitor mendapat notifikasi. | `[ ]` | |
| MON-07 | P1 | Login ulang peserta terpental dan pilih lanjutkan ujian. | Peringatan dan sisa waktu tampil; jawaban lama tetap ada dan ujian dapat dilanjutkan. | `[ ]` | |
| MON-08 | P1 | Tutup tab/browser peserta saat ujian berlangsung (gunakan sesi uji terpisah). | Dampak terhadap status, pencatatan pelanggaran, dan kemampuan lanjut sesuai kebijakan yang ditetapkan. | `[ ]` | |
| MON-09 | P0 | Akhiri sesi saat ada peserta belum mulai, sedang mengerjakan, terpental, dan sudah selesai. | Sesi berakhir; semua peserta yang belum selesai difinalisasi; peserta selesai tidak difinalisasi ulang secara keliru. | `[ ]` | |
| MON-10 | P1 | Buka kembali monitor sesi yang sudah selesai. | Aksi akhir sesi tidak lagi tersedia; tautan menuju rekap bekerja. | `[ ]` | |
| MON-11 | P1 | Gunakan monitor pada jaringan/peramban lambat dan biarkan polling berlangsung. | Tidak ada baris duplikat, angka negatif, notifikasi berulang terus-menerus, atau error JavaScript fatal. | `[ ]` | |

## 10. Rekap nilai, koreksi, analisis, dan hapus sesi

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| NIL-01 | P0 | Buka daftar Rekap Nilai sebelum ada sesi dan setelah sesi dibuat. | Tampilan kosong informatif; sesi milik pengawas tercantum dengan kode/judul yang benar. | `[ ]` | |
| NIL-02 | P0 | Buka detail rekap sesi dengan peserta selesai dari beberapa jenis soal. | NIM, nama, benar/total, poin, nilai, durasi pengerjaan, pelanggaran, status, dan catatan cocok; durasi peserta yang mengerjakan tidak selalu nol. | `[ ]` | |
| NIL-03 | P0 | Buka Koreksi Isian/Uraian, periksa jawaban dan rubrik, simpan skor 0, skor tengah, dan 100. | Skor tersimpan; nilai akhir peserta dihitung ulang; jumlah menunggu penilaian diperbarui. | `[ ]` | |
| NIL-04 | P1 | Kirim skor di bawah 0 atau di atas 100 tanpa validasi browser. | Nilai dibatasi 0–100 atau ditolak dengan pesan jelas; hasil tidak rusak. | `[ ]` | |
| AI-01 | P0 | Pastikan Ollama berjalan dengan model `qwen2.5:3b`, lalu buka aplikasi; siapkan jawaban Isian/Uraian yang belum dinilai dari sesi sebelumnya. | Antrean otomatis diproses saat startup; saran skor dan umpan balik tampil pada halaman koreksi, tetapi belum mengubah nilai peserta. | `[ ]` | |
| AI-02 | P0 | Kirim jawaban baru untuk Isian/Uraian, tunggu pemeriksaan AI, lalu simpan skor saran dan ulangi dengan skor yang diedit. | Jawaban diperiksa otomatis; nilai hanya berubah setelah pengawas menyimpan skor; pengawas dapat menerima atau mengubah saran. | `[ ]` | |
| AI-03 | P1 | Matikan Ollama atau gunakan model yang tidak tersedia, lalu kirim jawaban dan buka halaman koreksi. | Kesalahan AI tampil, jawaban tetap menunggu penilaian manual, dan aplikasi tetap berjalan. | `[ ]` | |
| NIL-05 | P0 | Dari Koreksi Isian/Uraian, coba ubah jawaban/sesi milik sesi pengawas lain menggunakan ID yang berbeda. | Perubahan ditolak dan data sesi lain tidak terbuka/berubah. | `[ ]` | |
| NIL-06 | P1 | Buka Analisis Butir per Peserta setelah beberapa hasil tersedia, lalu koreksi satu isian/uraian. | Rincian jawaban dan skor tampil per peserta; skor hasil koreksi ikut diperbarui di analisis. | `[ ]` | |
| NIL-07 | P1 | Periksa butir yang belum dijawab dan soal manual yang belum dinilai pada analisis. | Jawaban kosong dan jawaban menunggu koreksi dibedakan; skor manual tidak dihitung sebagai nol setelah dikoreksi. | `[ ]` | |
| NIL-08 | P0 | Batalkan dialog hapus sesi. | Sesi dan seluruh data tetap ada. | `[ ]` | |
| NIL-09 | P0 | Hapus satu sesi uji melalui konfirmasi, lalu buka daftar dan coba URL detailnya. | Hanya sesi uji beserta data turunannya yang terhapus; sesi lain tetap utuh. | `[ ]` | |
| NIL-10 | P1 | Coba buka rekap, koreksi, atau analisis dengan ID sesi invalid atau bukan milik pengawas. | Data tidak bocor; pengguna mendapat respons aman. | `[ ]` | |
| NIL-11 | P1 | Unduh PDF dari detail rekap sesi dengan beberapa peserta dan lebih dari satu halaman. | File PDF valid terunduh, memuat sesi dan seluruh baris peserta, termasuk nilai serta durasi. | `[ ]` | |

## 11. API, batas akses, dan ketahanan data

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| API-01 | P0 | Dari halaman ujian pilih jawaban; periksa Network untuk `POST /api/jawab`. | Request diterima sebagai URL-encoded; respons menunjukkan sukses atau error yang bisa ditindaklanjuti; jawaban masuk ke hasil/monitor. | `[ ]` | |
| API-02 | P0 | Dari halaman ujian kumpulkan; periksa `POST /api/submit` dan navigasi setelah respons. | Request sukses hanya sekali; hasil tersimpan dahulu; browser baru berpindah ke `/peserta/hasil` setelah sukses. | `[ ]` | |
| API-03 | P1 | Kirim ID peserta yang berbeda dari ID pada cookie peserta. | Endpoint menolak request; jawaban/status peserta lain tidak berubah. | `[ ]` | |
| API-04 | P1 | Coba buka `/api/monitor` dan `/api/baca_notif` tanpa login pengawas. | Request ditolak/dialihkan; data monitor/notifikasi tidak bocor. | `[ ]` | |
| API-05 | P1 | Kirim ID soal invalid, jawaban tidak valid, ID peserta invalid, dan form dengan field hilang. | Request ditolak dengan respons yang jelas; server tetap berjalan dan tidak membuat data parsial. | `[ ]` | |
| API-06 | P1 | Masukkan teks HTML/script sebagai nama, judul paket, catatan, teks soal, dan jawaban. | Nilai ditampilkan sebagai teks; tidak dijalankan sebagai script atau merusak tampilan. | `[ ]` | |
| API-07 | P1 | Uji URL dengan parameter ID malformed, parameter hilang, atau ID milik entitas lain. | Aplikasi memberi respons aman; tidak panic/500 dan tidak menampilkan data yang tidak dimiliki pengguna. | `[ ]` | |
| API-08 | P1 | Restart server setelah sesi/hasil uji dibuat, lalu login kembali. | Data yang sudah tersimpan tetap ada dan konsisten. | `[ ]` | |
| API-09 | P1 | Jalankan dua peserta menjawab dan submit hampir bersamaan. | Jawaban dan hasil masing-masing terpisah; tidak ada kehilangan atau pertukaran data peserta. | `[ ]` | |
| API-10 | P1 | Simulasikan koneksi lambat/putus saat menyimpan jawaban, memperingatkan, dan submit. | Error tidak dilaporkan sebagai sukses; retry tidak menggandakan hasil atau kehilangan jawaban terbaru. | `[ ]` | |

## 12. Distribusi dan instalasi Windows

| ID | Prioritas | Kasus dan langkah uji | Hasil yang diharapkan | Status | Catatan / ID bug |
|---|---|---|---|---|---|
| INST-01 | P0 | Pasang `CBT-Setup-x64.exe` pada Windows x64 yang belum memiliki Ollama. | Instalasi selesai tanpa perlu memasang Ollama/model secara terpisah; CBT dan AI lokal dapat dijalankan. | `[ ]` | |
| INST-02 | P0 | Jalankan CBT dari pintasan Start Menu dan login dengan akun awal. | Browser membuka aplikasi; basis data baru dibuat di `%LOCALAPPDATA%\CBT\data`; ubah password awal sebelum digunakan. | `[ ]` | |
| INST-03 | P0 | Periksa koneksi aplikasi dan proses Ollama saat penilaian Isian/Uraian. | Ollama hanya mendengarkan pada loopback; model berjalan lokal dan port Ollama tidak dibuka oleh aturan firewall. | `[ ]` | |
| INST-04 | P1 | Pasang dengan opsi firewall aktif; uji komputer peserta pada LAN privat, lalu jaringan publik. | TCP 8080 diizinkan hanya pada profil privat; aturan dihapus saat CBT di-uninstall. | `[ ]` | |
| INST-05 | P0 | Buat data ujian, uninstall CBT, lalu install ulang. | Data `%LOCALAPPDATA%\CBT\data` tetap tersimpan; instalasi ulang dapat membuka data yang ada. | `[ ]` | |
| INST-06 | P1 | Periksa installer dan isi folder aplikasi yang terpasang. | Tidak ada database/data pembuat paket di installer; README dan lisensi Ollama/Qwen ikut disertakan. | `[ ]` | |

## Laporan bug

Salin bagian ini untuk setiap bug:

```text
ID bug:
ID test case:
Judul singkat:
Prioritas: P0 / P1 / P2 / P3
Build dan browser:
Data uji (tanpa data pribadi):
Prasyarat:
Langkah reproduksi:
  1.
  2.
  3.
Hasil yang diharapkan:
Hasil aktual:
Frekuensi: selalu / sering / kadang-kadang
Screenshot atau rekaman:
Error Console / Network (hapus token, cookie, dan data sensitif):
```

## Ringkasan hasil

| Status | Jumlah |
|---|---:|
| Lulus | |
| Gagal | |
| Terblokir | |
| Dilewati | |
| Total bug ditemukan | |

### Bug yang paling berdampak

1.
2.
3.
