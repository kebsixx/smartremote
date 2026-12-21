use std::sync::atomic::{AtomicBool, Ordering};

// Bahasa UI. Satu sumber kebenaran supaya semua panel ikut berubah saat toggle di Pengaturan.
static EN: AtomicBool = AtomicBool::new(false);

pub fn set_en(en: bool) {
    EN.store(en, Ordering::Relaxed);
}

pub fn is_en() -> bool {
    EN.load(Ordering::Relaxed)
}

/// Format pesan dinamis: template Indonesia dan Inggris ditulis di call site,
/// karena `format!` hanya menerima literal.
#[macro_export]
macro_rules! trf {
    ($id:literal => $en:literal $(, $arg:expr)*) => {
        if $crate::i18n::is_en() {
            format!($en $(, $arg)*)
        } else {
            format!($id $(, $arg)*)
        }
    };
}

/// Terjemahan Inggris untuk teks UI Indonesia. Teks yang tidak ada di daftar tampil apa adanya.
pub fn tr(id: &str) -> &str {
    if !is_en() {
        return id;
    }
    match id {
        // ---------- umum / navigasi ----------
        "Ringkasan" => "Overview",
        "Aplikasi" => "Apps",
        "Makro" => "Macros",
        "Info TV" => "TV info",
        "Pengaturan" => "Settings",
        "Menu" => "Menu",
        "Remote untuk LG webOS" => "Remote for LG webOS",
        "Versi Plus" => "Plus",
        "Semua fitur terbuka, tanpa iklan." => "All features unlocked, no ads.",
        "Aplikasi mandiri. Tidak berafiliasi dengan LG." => "Independent app. Not affiliated with LG.",
        "Koneksi ke TV" => "TV connection",
        "Hubungkan" => "Connect",
        "Terhubung" => "Connected",
        "Belum terhubung" => "Not connected",
        "Muat" => "Load",
        "Muat ulang" => "Reload",
        "Daftar" => "List",
        "Kembali" => "Back",
        "Home" => "Home",
        "Info" => "Info",
        "Panduan" => "Guide",
        "Pengaturan TV" => "TV settings",
        "Mode Demo" => "Demo mode",
        "Coba Mode Demo" => "Try demo mode",
        "Cari TV" => "Find TV",
        "Ganti TV" => "Switch TV",
        "Bersih" => "Clear",
        "Bersihkan" => "Clear",
        "Hapus" => "Delete",
        "Kirim ke TV" => "Send to TV",
        "Klik Kiri" => "Left click",
        "Nyalakan" => "Power on",
        "Putuskan dari TV" => "Disconnect from TV",
        "Simpan Makro" => "Save macro",
        "Jeda 1 dtk" => "Pause 1s",
        "Kirim PIN" => "Send PIN",
        "Jalankan" => "Run",

        // ---------- ringkasan ----------
        "Kontrol TV" => "TV controls",
        "Matikan" => "Turn off",
        "Navigasi" => "Navigation",
        "Pointer" => "Pointer",
        "Keyboard" => "Keyboard",
        "Klik panah pada lingkaran, atau pakai tombol panah, Enter, dan Backspace di keyboard." => "Click the arrows on the ring, or use the arrow keys, Enter and Backspace on your keyboard.",
        "Geser jari atau tetikus di sini untuk menggerakkan kursor di TV" => "Drag your finger or mouse here to move the cursor on the TV",
        "Ketuk = pilih  ·  Klik kanan = kembali  ·  Gulir = scroll" => "Tap = select  ·  Right click = back  ·  Scroll = scroll",
        "Cocok untuk peramban dan aplikasi yang memakai kursor di layar TV." => "Works well for browsers and apps that use a cursor on the TV.",
        "Kirim teks ke TV" => "Send text to the TV",
        "Buka kolom pencarian atau isian di TV, ketik teksnya di sini, lalu tekan Kirim." => "Open a search or input field on the TV, type the text here, then press Send.",
        "Contoh: film action terbaru" => "e.g. latest action movie",
        "Teks muncul di kolom yang sedang aktif di TV." => "The text appears in the field that is active on the TV.",
        "Volume" => "Volume",
        "Bisu" => "Muted",
        "Saluran" => "Channel",
        "Pilih saluran lewat daftar" => "Pick a channel from the list",
        "Aksi Cepat" => "Quick actions",
        "Aplikasi cepat" => "Quick apps",
        "Semua aplikasi" => "All apps",
        "Daftar aplikasi belum dimuat dari TV. Buka Aplikasi lalu tekan Muat ulang." => "The app list has not been loaded from the TV. Open Apps and press Reload.",

        // ---------- overlay daftar channel ----------
        "Daftar Channel" => "Channel list",
        "Pilih channel untuk ditonton di TV." => "Pick a channel to watch on the TV.",
        "Cari channel atau nomor..." => "Search channel or number...",
        "Daftar channel belum ada" => "No channel list yet",
        "Tekan Muat untuk meminta ulang daftar dari TV." => "Press Load to request the list from the TV again.",
        "Tonton" => "Watch",
        "Klik channel untuk membukanya di TV." => "Click a channel to open it on the TV.",

        // ---------- aplikasi ----------
        "Aplikasi di TV" => "Apps on your TV",
        "Ketuk aplikasi untuk membukanya. Tanda bintang menyematkan aplikasi ke favorit di Ringkasan." => "Click an app to open it. The star pins an app to your favorites on Overview.",
        "Belum terhubung ke TV" => "Not connected to a TV",
        "Hubungkan ke TV dulu untuk melihat dan membuka aplikasi, atau coba Mode Demo." => "Connect to a TV first to see and open apps, or try Demo Mode.",
        "Favorit" => "Favorites",
        "Daftar aplikasi belum diterima dari TV." => "The app list has not been received from the TV.",
        "Tekan Muat ulang. Pastikan TV sudah menyetujui koneksi dari komputer ini." => "Press Reload. Make sure the TV has approved the connection from this computer.",
        "Aplikasi yang muncul tergantung pada TV dan region Anda." => "Available apps depend on your TV and region.",

        // ---------- makro ----------
        "Gabungkan beberapa tombol menjadi satu urutan, lalu jalankan dengan sekali tekan." => "Combine several buttons into one sequence and run it with a single press.",
        "Belum ada makro" => "No macros yet",
        "Susun makro pertama Anda di sebelah kanan." => "Build your first macro on the right.",
        "Contoh: Home, buka Film, Vol +." => "Example: Home, open Movies, Vol +.",
        "Buat makro baru" => "Create a new macro",
        "Beri nama, lalu ketuk tombol untuk menyusun urutannya." => "Name it, then tap buttons to build the sequence.",
        "Nama makro" => "Macro name",
        "Misalnya: Nonton Film" => "e.g. Movie night",
        "Tambahkan langkah" => "Add a step",
        "Belum ada langkah. Ketuk tombol di atas untuk menyusun urutan." => "No steps yet. Tap the buttons above to build the sequence.",

        // ---------- info tv ----------
        "Cari TV di jaringan, sambungkan, dan kelola TV yang pernah dipasangkan." => "Find TVs on your network, connect, and manage TVs you have paired before.",
        "PIN dari TV" => "PIN from the TV",
        "TV menampilkan kode PIN di layarnya. Ketik PIN di sini lalu kirim." => "The TV shows a PIN on its screen. Type it here and send.",
        "PIN" => "PIN",
        "Mencari lewat SSDP di semua antarmuka jaringan dan memindai port TV (3000) di jaringan lokal. Bisa sampai sekitar 10 detik." => "Searches via SSDP on all network interfaces and scans TV port (3000) on the local network. Can take about 10 seconds.",
        "Sedang mencari TV di jaringan lokal..." => "Searching for TVs on the local network...",
        "TV tidak muncul? Periksa ini:" => "TV not showing up? Check this:",
        "Pastikan TV menyala dan komputer serta TV tersambung ke jaringan yang sama." => "Make sure the TV is on and the computer and TV are on the same network.",
        "Di TV buka Pengaturan > Jaringan, lalu aktifkan Mobile TV On atau Turn On via Wi-Fi." => "On the TV open Settings > Network, then enable Mobile TV On or Turn On via Wi-Fi.",
        "Bila komputer memakai beberapa jaringan (LAN dan Wi-Fi), sambungkan ke jaringan yang sama dengan TV." => "If the computer uses several networks (LAN and Wi-Fi), connect to the same one as the TV.",
        "Isi alamat IP TV secara manual di bawah. Alamatnya terlihat di Pengaturan > Jaringan TV." => "Enter the TV IP address manually below. It is shown in Settings > Network on the TV.",
        "Atau isi alamat IP TV secara manual" => "Or enter the TV IP address manually",
        "Mode Demo (tanpa TV)" => "Demo mode (no TV)",
        "TV Tersimpan" => "Saved TVs",
        "Pilih TV untuk tersambung lagi tanpa mencari." => "Pick a TV to reconnect without searching.",
        "TV yang pernah terhubung tersimpan otomatis beserta kuncinya. Isi alamat MAC agar bisa dinyalakan dari jauh lewat Wake-on-LAN." => "TVs you have connected to are saved automatically with their key. Fill in the MAC address to turn the TV on remotely via Wake-on-LAN.",
        "Belum ada TV tersimpan." => "No saved TVs yet.",
        "MAC, mis. AA:BB:CC:DD:EE:FF" => "MAC, e.g. AA:BB:CC:DD:EE:FF",
        "Info Perangkat" => "Device info",
        "Nama TV" => "TV name",
        "Alamat IP" => "IP address",
        "Model" => "Model",
        "Status" => "Status",
        "Aktivitas terakhir" => "Recent activity",
        "Belum ada aktivitas." => "No activity yet.",

        // ---------- pengaturan ----------
        "Tema, mode tanpa TV, dan pintasan keyboard." => "Theme, demo mode, and keyboard shortcuts.",
        "Tema" => "Theme",
        "Empat tema lengkap; warna teks dan tombol ikut menyesuaikan." => "Four complete themes; text and button colors adapt.",
        "Dipakai" => "In use",
        "Pintasan keyboard" => "Keyboard shortcuts",
        "Berfungsi di tab Ringkasan, sub-tab Navigasi, saat tidak mengetik." => "Works on the Overview tab, Navigation sub-tab, when not typing.",
        "Bahasa" => "Language",
        "Indonesia atau English untuk seluruh teks aplikasi." => "Indonesian or English for all app text.",
        "Semua tombol bekerja tanpa TV memakai data contoh. Matikan untuk memakai TV sungguhan." => "All buttons work without a TV using sample data. Turn it off to use a real TV.",
        "Semua fitur di bawah ini sudah terbuka di aplikasi ini." => "All features below are unlocked in this app.",
        "Tentang" => "About",
        "Remote TV LG webOS lewat jaringan lokal. Mandiri dan tidak berafiliasi dengan LG. Pengaturan tersimpan di folder data pengguna." => "LG webOS TV remote over the local network. Independent and not affiliated with LG. Settings are stored in your user data folder.",

        // ---------- pesan dinamis ----------
        "Menghubungkan ke {}" => "Connecting to {}",
        "Terhubung ke {}" => "Connected to {}",
        "Menghubungkan ke {}. Izinkan koneksi bila TV bertanya." => "Connecting to {}. Allow the connection if the TV asks.",
        "{} TV atau kandidat ditemukan." => "{} TV(s) or candidates found.",
        "TV {}" => "TV {}",
        "Membuka {}..." => "Opening {}...",
        "Membuka {} (demo)" => "Opening {} (demo)",
        "Membuka channel {}..." => "Opening channel {}...",
        "Terkirim ke TV: {}" => "Sent to TV: {}",
        "[Demo] Membuka {}" => "[Demo] Opening {}",
        "[Demo] Mengetik: {}" => "[Demo] Typing: {}",
        "[Demo] Volume {}" => "[Demo] Volume {}",
        "[Demo] Channel {}" => "[Demo] Channel {}",
        "[Demo] Channel {} {}" => "[Demo] Channel {} {}",
        "[Demo] Tombol {}" => "[Demo] Button {}",
        "Jeda {} dtk" => "Pause {}s",
        "Jeda {} ms" => "Pause {} ms",
        "Buka {}" => "Open {}",
        "Tulis \"{}\"" => "Type \"{}\"",
        "  >  +{} lagi" => "  >  +{} more",
        "{} dihapus dari favorit." => "{} removed from favorites.",
        "{} ditambahkan ke favorit." => "{} added to favorites.",
        "Menjalankan makro {}..." => "Running macro {}...",
        "Makro {} dihapus." => "Macro {} deleted.",
        "{} dihapus dari daftar." => "{} removed from the list.",
        "Tema {} dipakai." => "Theme {} applied.",

        "Cari TV di Wi-Fi" => "Find TV on Wi-Fi",
        "Daftar Saluran" => "Channel list",

        // ---------- data demo & label tombol ----------
        "TV Ruang Keluarga" => "Family Room TV",
        "Siaran Demo HD" => "Demo Broadcast HD",
        "Berita Demo" => "Demo News",
        "Olahraga Demo" => "Demo Sports",
        "Film Demo" => "Demo Movies",
        "Anak Demo" => "Demo Kids",
        "Musik Demo" => "Demo Music",
        "Dokumenter Demo" => "Demo Documentary",
        "Kuliner Demo" => "Demo Cooking",
        "Siaran TV" => "Live TV",
        "Film" => "Movies",
        "Musik" => "Music",
        "Galeri Foto" => "Photo gallery",
        "Peramban" => "Browser",
        "Input HDMI" => "HDMI input",
        "Game" => "Games",
        "Mode Demo, semua tombol aktif tanpa TV" => "Demo mode, all buttons active without a TV",
        "Terhubung ke TV" => "Connected to the TV",
        "TV meminta PIN, buka Info TV" => "TV is asking for a PIN, open TV info",
        "Keluar Demo" => "Exit demo",
        "Mundur" => "Rewind",
        "Jeda" => "Pause",
        "Maju" => "Forward",
        "Dayakan" => "Power",
        "Suara" => "Sound",
        "Urutan" => "Sequence",
        "Matikan TV" => "Turn off TV",
        "Atas" => "Up",
        "Bawah" => "Down",
        "Kiri" => "Left",
        "Kanan" => "Right",
        "Merah" => "Red",
        "Hijau" => "Green",
        "Kuning" => "Yellow",
        "Biru" => "Blue",
        "Aktif" => "On",
        "Mati" => "Off",
        "Buka" => "Open",

        // ---------- deskripsi tema ----------
        "Abu hangat dengan aksen amber." => "Warm gray with an amber accent.",
        "Biru tinta dengan aksen langit." => "Ink blue with a sky accent.",
        "Kertas hangat untuk ruangan remang." => "Warm paper for a dim room.",
        "Ungu senja dengan aksen mawar." => "Dusk plum with a rose accent.",

        // ---------- pintasan & daftar fitur ----------
        "Panah atas, bawah, kiri, kanan" => "Arrow up, down, left, right",
        "Menggerakkan pilihan di TV" => "Moves the selection on the TV",
        "OK atau pilih" => "OK or select",
        "Keluar" => "Exit",
        "+ dan -" => "+ and -",
        "Volume naik dan turun" => "Volume up and down",
        "Bisu atau nyalakan suara" => "Mute or unmute",
        "Remote lengkap: navigasi, volume, channel, media, angka" => "Full remote: navigation, volume, channel, media, numbers",
        "Peluncur aplikasi TV dengan favorit yang tersemat di Ringkasan" => "TV app launcher with favorites pinned to Overview",
        "Keyboard untuk mengirim teks ke kolom isian di TV" => "Keyboard to send text to input fields on the TV",
        "Pointer untuk menggerakkan kursor dan menggulir" => "Pointer to move the cursor and scroll",
        "Makro: banyak tombol dijalankan berurutan" => "Macros: many buttons run in sequence",
        "TV tersimpan tanpa batas, plus nyalakan lewat Wake-on-LAN" => "Unlimited saved TVs, plus power on via Wake-on-LAN",
        "Empat tema: Grafit, Samudra, Kertas, dan Senja" => "Four themes: Grafit, Samudra, Kertas, and Senja",

        _ => id,
    }
}
