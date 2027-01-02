# Changelog

Riwayat perubahan, terbaru di atas. Tiap versi memakai baris `id:` untuk bahasa
Indonesia dan `en:` untuk bahasa Inggris. Tampil di dialog "Yang baru".

## 1.2.17
id: Perapihan panel Infrared: tombol warna Merah/Hijau/Kuning/Biru kini berupa bar warna asli dalam satu baris (tinggi visual 32dp, area sentuh tetap 48dp). Transport jadi 3 kolom (Mundur, Play/Jeda, Maju) supaya label tidak terpotong, Play dan Jeda digabung satu tombol toggle, Stop dan Daftar turun ke baris 2 kolom, dan baris dobel Info/Exit dihapus.
en: Infrared panel cleanup: Red/Green/Yellow/Blue keys are now real color bars in one row (32dp visual height, 48dp touch target). Transport is a 3-column row (Rewind, Play/Pause, Forward) so labels are no longer clipped, Play and Pause are merged into one toggle button, Stop and List moved to a 2-column row, and the duplicate Info/Exit row was removed.

## 1.2.16
id: Slider volume tidak lagi mepet: knob di ujung 0/100 diberi ruang di kiri-kanan trek dan jarak antarkontrol di HP ditambah. Ikon segmented WiFi/Inframerah kini pakai ikon WiFi untuk WiFi dan ikon sensor (sinyal IR) untuk Inframerah.
en: Volume slider breathing room: the knob at 0/100 no longer hugs the minus/plus buttons (end padding on the track) and spacing between controls on phones is wider. The WiFi/Infrared segmented toggle now uses the WiFi icon for WiFi and a sensor icon (IR signal) for Infrared.

## 1.2.15
id: Ikon Back kini memakai Material Symbols "reply" (panah balik). Di layar sempit/Android, field IP manual + tombol Hubungkan dan field MAC + tombol Nyalakan kini tersusun vertikal (field penuh di atas, tombol selebar penuh di bawah) jadi tidak ada lagi celah dan label tombol tidak terpotong.
en: Back icon now uses Material Symbols "reply" (curved return arrow). On narrow/Android screens, the manual IP field + Connect button and the MAC field + Power on button now stack vertically (full-width field above, full-width button below) so there is no awkward gap and button labels are never clipped.

## 1.2.14
id: Memperbaiki tata letak bagian Tema di Pengaturan Android: judul "Tema" dan badge PLUS kini sejajar vertikal di tengah, serta deskripsi kartu tema kini dibungkus dan dipotong di dalam kartu sehingga tidak meluap ke kartu sebelahnya pada layar atau font lebih lebar.
en: Fixed the Theme section layout in Android Settings: the "Theme" heading and PLUS badge are now vertically centered, and theme card descriptions wrap and clip inside the card bounds so they no longer overflow into adjacent cards on narrower or wider-font screens.

## 1.2.13
id: Ikon aplikasi kini memakai Material Symbols Rounded (subset 44 glyph), menggantikan gambar manual lama. Sekalian perapihan spacing: field teks Android kini sejajar tinggi dengan tombol 48dp di Info TV (IP manual dan MAC), tombol "Nyalakan/Power on" tidak terpotong lagi, badge PLUS di Pengaturan tidak menabrak subjudul, dan kartu tema lebih lega dengan jarak antarbaris seragam.
en: App icons now use Material Symbols Rounded (44-glyph subset), replacing the old hand-drawn set. Plus spacing polish: Android text fields now match the 48dp button height in TV info (manual IP and MAC rows), the "Power on" button is no longer clipped, the PLUS badge in Settings no longer touches the subtitle, and theme cards are roomier with uniform row gaps.

## 1.2.12
id: Di Android, tab Ringkasan kini bisa digeser kiri/kanan untuk berganti mode WiFi ↔ Inframerah; tombol WiFi/Inframerah menjadi pill bersegmen dengan indikator yang bergeser. Geser dari slider volume tidak memicu pergantian mode.
en: On Android, the Overview tab can now be swiped left/right to switch between WiFi and Infrared modes; the WiFi/Inframerah toggle is now a segmented pill with a sliding indicator. Swiping from the volume slider does not switch modes.

## 1.2.11
id: Perbaikan pasang pembaruan dari dalam aplikasi: izin REQUEST_INSTALL_PACKAGES ditambahkan, aplikasi membuka halaman izin "Install unknown apps" bila belum aktif, penulisan APK ke folder Download diperbaiki (`_display_name`), dan pesan error Java kini menampilkan penyebab aslinya.
en: Fixed in-app update installation: added REQUEST_INSTALL_PACKAGES, the app opens the "Install unknown apps" permission page when needed, fixed APK copy to Downloads (`_display_name`), and Java error messages now show the real cause.

## 1.2.10
id: Tampilan Android dirapikan: konten mengikuti inset asli status bar, poni, dan gesture bar; bilah navigasi bawah tidak lagi tertimpa; tombol remote bawah hanya muncul di tab Ringkasan dan kini ikon saja; kartu lebih bersih; dialog "Yang baru" tidak lagi kosong saat dibuka manual.
en: Android UI polish: content follows real status-bar, cutout, and gesture-bar insets; bottom navigation is no longer overlapped; the remote thumb bar appears only on Overview and is icon-only; cleaner cards; the What's new dialog is no longer empty when opened manually.

## 1.2.9
id: Cek pembaruan kini memakai fallback redirect GitHub bila API terkena rate-limit (HTTP 403), jadi tombol Pasang muncul lagi di jaringan mana pun.
en: Update checks now fall back to the GitHub redirect path when the API is rate-limited (HTTP 403), so the Install button appears again on any network.

## 1.2.8
id: Pembaruan dari dalam aplikasi Android kini mengunduh APK sendiri lalu membuka installer sistem — tidak lagi lewat browser. Ikon adaptif diperbaiki agar tidak kepotong masker launcher.
en: Android in-app updates now download the APK inside the app and open the system installer — no more browser detour. Adaptive icon fixed so launcher masks no longer crop it.

## 1.2.7
id: Android kini punya ikon aplikasi sendiri (adaptif, dari artwork yang sama dengan versi Windows) — tidak lagi memakai ikon robot bawaan.
en: Android now has its own app icon (adaptive, from the same artwork as the Windows build) instead of the default Android robot.

## 1.2.6
id: Versi Android perdana: remote WiFi lengkap untuk LG webOS plus mode Infrared memakai pemancar IR HP (tombol thumb bar, navigasi bawah ala Material).
en: First Android release: full WiFi remote for LG webOS plus an Infrared mode using the phone's IR blaster (thumb bar, Material-style bottom navigation).
id: Perbaikan IR: izin TRANSMIT_IR dan API platform yang benar (hasIrEmitter), pesan error kini menampilkan penyebab dari sistem.
en: Infrared fixes: proper TRANSMIT_IR permission and platform API (hasIrEmitter), with system error messages shown in the app.
id: Layout ponsel: tab Makro, Info TV, dan Pengaturan kini menumpuk rapi di layar sempit dan target sentuh minimum 48dp.
en: Phone layout: Macros, TV info, and Settings now stack cleanly on narrow screens with 48dp minimum touch targets.

## 1.2.5
id: D-pad kini berbentuk empat tombol panah terpisah di sekitar tombol OK, seperti referensi desain.
en: The D-pad is now four separate arrow keys around the OK button, like the design reference.

## 1.2.4
id: Panah D-pad dibuat lebih tipis seperti referensi desain, tetap dengan ujung bulat.
en: D-pad arrows are thinner to match the design reference, still with round ends.

## 1.2.3
id: Panah D-pad jadi chevron dengan ujung bulat penuh, tidak lagi terlihat tumpul.
en: D-pad arrows are now chevrons with fully round ends instead of blunt triangles.

## 1.2.2
id: Semua tema: ikon dan panah D-pad kini bersudut bulat agar menyatu dengan tombol yang membulat.
en: All themes: icons and D-pad arrows now have rounded corners to match the rounded buttons.

## 1.2.1
id: Tema Pastel: ikon dan panah D-pad kini bersudut bulat agar menyatu dengan tema.
en: Pastel theme: icons and D-pad arrows now have rounded corners to match the theme.

## 1.2.0
id: Tema kelima "Pastel": latar krem lembut dengan aksen pastel, kartu dan tombol lebih membulat.
en: Fifth theme "Pastel": soft cream background with pastel accents, rounder cards and pill buttons.

## 1.1.0
id: Nama aplikasi panjang di Mode Ringkas tidak lagi tumpang tindih.
id: Dialog "Yang baru" sekarang juga muncul untuk pengguna lama yang pertama kali membuka versi ini.
en: Long app names in Compact Mode no longer overlap.
en: The "What's new" dialog now also appears for existing users opening this version for the first time.

## 1.0.6
id: Mode Ringkas: remote satu kolom yang ramping, dibuka dari tombol di bilah atas.
id: Dialog "Yang baru" muncul sekali setelah pembaruan, dan bisa dibuka lagi dari kartu Tentang.
en: Compact Mode: a slim single-column remote, opened from the button in the top bar.
en: A "What's new" dialog appears once after an update, and can be reopened from the About card.

## 1.0.5
id: Renderer lebih ringan: memori turun dari sekitar 280 MB ke sekitar 47 MB, ukuran aplikasi dari 16 MB ke 9 MB.
en: Lighter renderer: memory drops from about 280 MB to about 47 MB, app size from 16 MB to 9 MB.

## 1.0.4
id: Nama tema ikut bahasa antarmuka: Graphite, Ocean, Paper, Dusk dalam bahasa Inggris.
en: Theme names follow the interface language: Graphite, Ocean, Paper, Dusk in English.
