# VaultForge Mimari Notları

## Genel mimari

VaultForge iki katmandan oluşur:

1. **Frontend:** Svelte + TypeScript. Kullanıcı arayüzü, tema/dil tercihleri, arama/filtreleme, clipboard temizleme, otomatik kilitlenme ve güvenlik merkezi ekranlarını yönetir.
2. **Backend:** Rust + Tauri. SQLite işlemleri, Argon2id doğrulama, AES-256-GCM şifreleme/çözme, ana parola değiştirme, şifreli yedek üretimi ve denetim günlüğü burada yapılır.

Frontend, Tauri `invoke` komutlarıyla Rust tarafını çağırır. Hassas kriptografik işlem TypeScript tarafında yapılmaz.

## Veritabanı

SQLite veritabanı uygulamanın yerel app-data klasöründe oluşturulur.

### `settings`

| Alan | Açıklama |
| --- | --- |
| `key` | Ayar adı |
| `value` | Ayar değeri |

Saklanan ana değerler:

- `password_hash`: Argon2id PHC formatında ana parola doğrulama hash'i
- `vault_salt`: Şifreleme anahtarı türetmek için kullanılan salt
- `schema_version`: Yerel veritabanı şema sürümü

### `vault_items`

| Alan | Açıklama |
| --- | --- |
| `id` | Kayıt ID |
| `nonce` | AES-GCM nonce, Base64 |
| `ciphertext` | Şifreli JSON gövdesi, Base64 |
| `created_at` | ISO tarih |
| `updated_at` | ISO tarih |

Kayıt başlığı, kullanıcı adı, URL, not, gizli alan, etiketler, favori bilgisi ve rotasyon tarihi aynı JSON gövdesinin içinde şifrelenir.

### `audit_events`

| Alan | Açıklama |
| --- | --- |
| `id` | Olay ID |
| `action` | Olay türü |
| `detail` | Hassas bilgi içermeyen açıklama |
| `created_at` | ISO tarih |

Denetim günlüğü parola veya gizli alan saklamaz.

## Kriptografi akışı

1. İlk kurulumda ana parola için Argon2id PHC hash üretilir.
2. Şifreleme anahtarı için ayrı 32 byte salt üretilir.
3. Ana parola + vault salt ile 32 byte AES anahtarı türetilir.
4. Her kayıt için rastgele 12 byte nonce üretilir.
5. Kayıt JSON'u AES-256-GCM ile şifrelenir.
6. Kasa kilitlenince bellekteki anahtar zeroize edilir.
7. Ana parola değişince tüm kayıtlar eski anahtarla çözülür ve yeni anahtarla yeniden şifrelenir.

## Backend komutları

- `app_status`
- `setup_vault`
- `unlock_vault`
- `lock_vault`
- `list_items`
- `create_item`
- `update_item`
- `delete_item`
- `reveal_item`
- `security_report`
- `list_audit_events`
- `change_master_password`
- `export_encrypted_backup`
- `compact_database`
- `generate_password`
- `analyze_password`
- `database_path`

## Bilinçli sınırlamalar

Bu sürümde şunlar hâlâ üretim seviyesi için tamamlanması gereken başlıklardır:

- OS keychain / TPM / Secure Enclave bağlama
- SQLCipher ile tam veritabanı şifreleme
- Bellek dökümü saldırılarına karşı ileri seviye platform hardening
- Bağımsız kriptografi denetimi
- Tarayıcı eklentisi ve mobil istemci
- Şifreli yedekten içe aktarma akışı
