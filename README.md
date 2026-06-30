# VaultForge — Secure Desktop Password Manager

VaultForge, Rust, Tauri ve Svelte ile geliştirilmiş yerel çalışan modern bir masaüstü parola yöneticisi ve güvenli kasa uygulamasıdır.

Uygulama; parolaları, API anahtarlarını, güvenli notları ve hassas bilgileri yerel SQLite veritabanında saklar. Ancak hassas kayıtlar veritabanına düz metin olarak yazılmaz. Her kayıt, JSON formatına dönüştürülür ve AES-256-GCM ile şifrelenmiş şekilde saklanır.

Ana parola sistemi Argon2id ile korunur. Kullanıcının ana parolası hiçbir zaman düz metin olarak veritabanına kaydedilmez. Kasa açıldığında ana paroladan türetilen 256-bit şifreleme anahtarı yalnızca geçici olarak bellekte tutulur ve kasa kilitlendiğinde bellekten temizlenir.

> **Security Notice**  
> Hiçbir yazılım mutlak anlamda “kırılamaz” değildir. VaultForge; güçlü kriptografik yöntemler, yerel veri saklama, ana parola doğrulama, kayıt bazlı şifreleme ve açık tehdit modeliyle tasarlanmış ciddi bir CV/portföy projesidir. Gerçek üretim kullanımı için bağımsız güvenlik denetimi, kriptografi incelemesi ve platform bazlı ek güvenlik kontrolleri gerekir.

---

## Features

### Core Vault Features

- Master password authentication
- Local encrypted vault
- SQLite-based local storage
- AES-256-GCM encrypted record payloads
- Argon2id password hashing
- Password, API key, secure note and server credential storage
- Record creation, update and deletion
- Favorite records
- Blackbox vault grouping
- Search and filtering
- Password rotation tracking
- Automatic vault lock
- Clipboard cleanup after copying sensitive data

### Password Tools

- Built-in password generator
- Automatic strong password suggestion
- One-click password fill
- Animated password insertion effect
- Password visibility toggle
- Password strength scoring
- Weak password detection
- Reused password detection
- Expired password detection

### Security Center

- Vault health overview
- Average password score
- Weak password counter
- Reused password counter
- Expired record counter
- Audit log for important security events
- Master password change
- Full vault re-encryption after master password change
- Encrypted JSON backup export
- SQLite WAL cleanup and database compaction

### UI / UX

- Modern command-center interface
- Dark and light theme support
- Turkish and English interface support
- Aurora and mesh background animations
- Smooth card transitions
- Glassmorphism-based visual design
- Responsive layout
- Reduced motion support with `prefers-reduced-motion`
- Keyboard shortcuts:
  - `Ctrl + L` — Lock vault
  - `Ctrl + N` — New record

---

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop Framework | Tauri v2 |
| Backend | Rust |
| Frontend | Svelte 5 |
| Language | TypeScript |
| Database | SQLite / rusqlite |
| Encryption | AES-256-GCM |
| Password Hashing | Argon2id |
| Build Tool | Vite |

---

## Project Structure

```text
vaultforge/
├─ src/                    # Svelte + TypeScript frontend
│  ├─ assets/              # SVG assets and visuals
│  ├─ lib/                 # API layer and shared types
│  ├─ App.svelte           # Main application interface
│  └─ app.css              # Theme, animations and responsive UI
│
├─ src-tauri/              # Rust + Tauri backend
│  ├─ src/lib.rs           # SQLite, encryption, Argon2 and Tauri commands
│  ├─ src/main.rs          # Tauri entry point
│  ├─ Cargo.toml           # Rust dependencies
│  └─ tauri.conf.json      # Tauri configuration
│
├─ docs/
│  ├─ ARCHITECTURE.md
│  ├─ CV_NOTES.md
│  ├─ ROADMAP.md
│  ├─ SECURITY_CHECKLIST.md
│  ├─ THREAT_MODEL.md
│  ├─ UI_UX_NOTES.md
│  ├─ V0_3_FEATURES.md
│  └─ V0_4_UI_REDESIGN.md
│
├─ package.json
├─ vite.config.ts
└─ README.md
