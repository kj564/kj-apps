# YTM — YouTube Music Web (mobile)

Versi web mobile dari [ytm-rs / Aeri](https://github.com/grapedjuice/ytm-rs),
gaya Apple Music: dark, artwork besar, tab bar bawah
(Listen Now / Browse / Search / Library), mini player, now playing sheet.
Mobile-only, tanpa pikir desktop.

Live: https://kj564.github.io/kj-apps/

## Cara kerja

- Statis murni (GitHub Pages), satu file `index.html` + PWA manifest + service worker.
- Cari lagu: Piped publik (beberapa instance fallback), cadangan Innertube search.
- Putar audio: endpoint `/ytm/player` di resolver Vercel
  (`nobar-stream.vercel.app/api/nobar`) yang mengambil format audio Innertube
  ANDROID_VR. Audio diputar langsung dari googlevideo oleh browser.
- Queue, next/prev, seek, acak, ulang, suka lokal, riwayat, Media Session API.

## Login

Tab Library: tempel header Cookie dari music.youtube.com.
Cookie hanya disimpan di `localStorage` browser ini dan diteruskan per request
ke resolver sebagai header `X-YTM-Cookie`; tidak disimpan di server atau repo.
Library akun (liked playlists) dimuat lewat `/ytm/innertube` proxy.
Tanpa login semua fitur dengar tetap jalan.

## Batasan jujur

- Login cookie manual, bukan OAuth resmi; cookie bisa kedaluwarsa.
- Library akun belum terverifikasi dengan akun asli pemilik.
- Instance Piped publik bisa mati sewaktu-waktu; fallback berlapis disiapkan.
- Bukan aplikasi resmi YouTube/Google/Apple.
