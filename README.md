# VaultForge — Masaüstü Parola Yöneticisi ve Güvenli Kasa

VaultForge, Rust + Tauri + Svelte kullanılarak geliştirilmiş yerel çalışan, modern arayüzlü bir parola yöneticisi/güvenli kasa uygulamasıdır. Hassas kayıtlar SQLite içinde düz metin saklanmaz; kayıt gövdesi JSON olarak AES-256-GCM ile şifrelenir. Ana parola Argon2id ile doğrulanır ve aynı paroladan türetilen 256-bit anahtar yalnızca kasa açıkken bellekte tutulur.

> Güvenlik notu: Hiçbir yazılım “asla kırılamaz” değildir. Bu proje güçlü güvenlik katmanları, iyi pratikler ve açık tehdit modeliyle tasarlanmış CV/portföy seviyesinde ciddi bir uygulamadır. Gerçek üretim kullanımı için bağımsız güvenlik denetimi, kriptografi incelemesi ve platform bazlı hardening gerekir.

## Teknoloji yığını

- Rust
- Tauri v2
- SQLite / rusqlite
- AES-256-GCM
- Argon2id
- TypeScript
- Svelte 5
- Vite

## 0.2.0 ile eklenenler

### UI / UX

- Tamamen yenilenmiş cam efekti/glassmorphism arayüz
- Akıcı geçişler, parlayan aksiyon butonları, yumuşak kart animasyonları
- Koyu/açık tema desteği
- Türkçe/İngilizce arayüz seçimi
- Sol navigasyon: Kasa / Güvenlik / Ayarlar
- Arama ve filtreleme: tüm kayıtlar, favoriler, zayıf kayıtlar, süresi geçmiş kayıtlar
- Güvenlik skoru halkaları ve istatistik kartları
- SVG tabanlı özel kasa görseli
- Mobil ve küçük ekranlara uyumlu responsive yapı
- Hareket hassasiyeti olan kullanıcılar için `prefers-reduced-motion` desteği

### Yeni uygulama özellikleri

- Favori kayıt işaretleme
- Parola rotasyon tarihi / süresi geçmiş kayıt uyarısı
- Güvenlik merkezi
- Ortalama parola skoru, zayıf parola sayısı, tekrar kullanılan parola sayısı
- Denetim günlüğü: kilit açma, hatalı giriş, kayıt oluşturma/güncelleme/silme, yedek alma
- Ana parola değiştirme ve tüm kayıtları yeni anahtarla yeniden şifreleme
- Şifreli JSON yedek üretme
- SQLite WAL temizleme ve veritabanı sıkıştırma
- Gizli alanı 30 saniye sonra otomatik gizleme
- Clipboard temizleme
- Klavye kısayolları: `Ctrl+L` kilitleme, `Ctrl+N` yeni kayıt

## Kurulum

Gerekenler:

- Node.js 20+
- Rust stable toolchain
- Windows kullanıyorsan Microsoft WebView2 Runtime

```bash
npm install
npm run tauri dev
```

Üretim paketi almak için:

```bash
npm run tauri build
```

## Proje yapısı

```text
vaultforge/
├─ src/                    # Svelte + TypeScript arayüzü
│  ├─ assets/              # SVG görseller
│  ├─ lib/                 # API ve tipler
│  ├─ App.svelte           # Ana uygulama arayüzü
│  └─ app.css              # Tema, animasyon, responsive UI
├─ src-tauri/              # Rust + Tauri backend
│  ├─ src/lib.rs           # SQLite, şifreleme, Argon2, güvenlik komutları
│  ├─ src/main.rs
│  ├─ Cargo.toml
│  └─ tauri.conf.json
├─ docs/
│  ├─ ARCHITECTURE.md
│  ├─ CV_NOTES.md
│  ├─ SECURITY_CHECKLIST.md
│  ├─ THREAT_MODEL.md
│  └─ UI_UX_NOTES.md
└─ README.md
```

## Güvenlik modeli

- Ana parola veritabanına düz metin olarak yazılmaz.
- Ana parola doğrulaması Argon2id PHC hash ile yapılır.
- Şifreleme anahtarı Argon2id ile ana paroladan ve ayrı rastgele salt değerinden türetilir.
- Her kayıt için ayrı 96-bit nonce üretilir.
- Kayıt gövdesi JSON olarak AES-256-GCM ile şifrelenir.
- AES-GCM hem gizlilik hem bütünlük sağlar.
- Kasa kilitlenince bellekteki anahtar zeroize edilir.
- Ana parola değişince tüm kayıtlar yeni anahtarla yeniden şifrelenir.
- Şifreli yedek düz metin parola içermez; yine de offline brute-force riskinden dolayı özel tutulmalıdır.

## CV cümlesi

Rust, Tauri ve Svelte kullanarak AES-256-GCM kayıt şifrelemeli, Argon2id ana parola doğrulamalı, yerel SQLite üzerinde çalışan, çok dilli ve tema destekli masaüstü parola yöneticisi geliştirdim.

## v0.3.0 Premium UX Update

Bu sürümde arayüz ve kullanıcı deneyimi genişletildi:

- Otomatik önerilen güçlü parola kartı
- Parolayı animasyonlu şekilde input alanına yazdırma
- Kara kutu kasaları ve kasa bazlı filtreleme
- Hamburger özellik menüsü
- Gizlilik modu
- Hızlı kayıt şablonları
- Rotasyon planlayıcı
- Daha yoğun animasyon, parçacık alanı ve premium glass UI

Frontend doğrulama:

```bash
npx svelte-check --tsconfig ./tsconfig.json
npm run build
```

Bu ortamda Rust/Cargo bulunmadığı için Tauri binary derlemesi burada çalıştırılamadı; frontend build ve Svelte tip kontrolü başarıyla geçmiştir.


## v0.4.0 UI/UX Redesign

Bu sürümde önceki arayüz tamamen kaldırıldı ve sıfırdan yeni bir komut merkezi arayüzü kuruldu. Yeni sürüm; üst navigasyon, aurora/mesh arka plan animasyonları, daha akıcı kart geçişleri, otomatik parola önerisi popover'ı, typewriter parola doldurma efekti, yeni güvenlik kokpiti ve daha sade kayıt akışı içerir.

Detaylar için: `docs/V0_4_UI_REDESIGN.md`
