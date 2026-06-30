use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use anyhow::{anyhow, Context, Result as AnyResult};
use argon2::password_hash::SaltString;
use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use rand::rngs::OsRng as RandOsRng;
use rand::seq::SliceRandom;
use rand::Rng;
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};
use zeroize::Zeroize;

const SETTING_PASSWORD_HASH: &str = "password_hash";
const SETTING_VAULT_SALT: &str = "vault_salt";
const SETTING_SCHEMA_VERSION: &str = "schema_version";
const SCHEMA_VERSION: &str = "2";

struct AppState {
    conn: Mutex<Connection>,
    key: Mutex<Option<[u8; 32]>>,
    db_path: PathBuf,
}

impl AppState {
    fn new(conn: Connection, db_path: PathBuf) -> Self {
        Self {
            conn: Mutex::new(conn),
            key: Mutex::new(None),
            db_path,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppStatus {
    setup_required: bool,
    unlocked: bool,
    item_count: i64,
    version: String,
    db_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionInfo {
    unlocked: bool,
    item_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct VaultItemInput {
    title: String,
    item_type: String,
    username: Option<String>,
    secret: String,
    url: Option<String>,
    notes: Option<String>,
    tags: Vec<String>,
    #[serde(default)]
    favorite: bool,
    #[serde(default)]
    expires_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct VaultItemPayload {
    title: String,
    item_type: String,
    username: Option<String>,
    secret: String,
    url: Option<String>,
    notes: Option<String>,
    tags: Vec<String>,
    #[serde(default)]
    favorite: bool,
    #[serde(default)]
    expires_at: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct VaultItemSummary {
    id: i64,
    title: String,
    item_type: String,
    username: Option<String>,
    url: Option<String>,
    notes: Option<String>,
    tags: Vec<String>,
    favorite: bool,
    expires_at: Option<String>,
    created_at: String,
    updated_at: String,
    strength_score: u8,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VaultItemFull {
    id: i64,
    title: String,
    item_type: String,
    username: Option<String>,
    secret: String,
    url: Option<String>,
    notes: Option<String>,
    tags: Vec<String>,
    favorite: bool,
    expires_at: Option<String>,
    created_at: String,
    updated_at: String,
    strength_score: u8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PasswordOptions {
    length: usize,
    lowercase: bool,
    uppercase: bool,
    numbers: bool,
    symbols: bool,
}

#[derive(Debug, Serialize, Clone)]
struct PasswordAnalysis {
    score: u8,
    label: String,
    suggestions: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SecurityReport {
    item_count: usize,
    weak_count: usize,
    reused_count: usize,
    expired_count: usize,
    average_score: u8,
    security_score: u8,
    recommendations: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuditEvent {
    id: i64,
    action: String,
    detail: Option<String>,
    created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupDocument {
    app: String,
    backup_version: u8,
    exported_at: String,
    app_version: String,
    password_hash: String,
    vault_salt: String,
    rows: Vec<BackupRow>,
    warning: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupRow {
    id: i64,
    nonce: String,
    ciphertext: String,
    created_at: String,
    updated_at: String,
}

struct EncryptedRow {
    id: i64,
    nonce: String,
    ciphertext: String,
    created_at: String,
    updated_at: String,
}

fn map_err<T>(result: AnyResult<T>) -> std::result::Result<T, String> {
    result.map_err(|err| err.to_string())
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn today_iso_date() -> String {
    Utc::now().date_naive().to_string()
}

fn secure_argon2() -> Argon2<'static> {
    // High-cost profile for a local desktop vault: 96 MiB memory, 4 iterations, 2 lanes.
    // For older machines, this can be benchmarked and tuned in a release profile.
    let params = Params::new(96 * 1024, 4, 2, Some(32)).expect("valid Argon2id parameters");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

fn init_database(conn: &Connection) -> AnyResult<()> {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = FULL;
        PRAGMA temp_store = MEMORY;
        PRAGMA trusted_schema = OFF;

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS vault_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nonce TEXT NOT NULL,
            ciphertext TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS audit_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            action TEXT NOT NULL,
            detail TEXT,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_vault_items_updated_at ON vault_items(updated_at DESC);
        CREATE INDEX IF NOT EXISTS idx_audit_events_created_at ON audit_events(created_at DESC);
        "#,
    )?;
    set_setting(conn, SETTING_SCHEMA_VERSION, SCHEMA_VERSION)?;
    Ok(())
}

fn get_setting(conn: &Connection, key: &str) -> AnyResult<Option<String>> {
    let value = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    Ok(value)
}

fn set_setting(conn: &Connection, key: &str, value: &str) -> AnyResult<()> {
    conn.execute(
        "INSERT INTO settings(key, value) VALUES(?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn set_setting_tx(tx: &rusqlite::Transaction<'_>, key: &str, value: &str) -> AnyResult<()> {
    tx.execute(
        "INSERT INTO settings(key, value) VALUES(?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn write_audit(conn: &Connection, action: &str, detail: Option<&str>) {
    let _ = conn.execute(
        "INSERT INTO audit_events(action, detail, created_at) VALUES(?1, ?2, ?3)",
        params![action, detail, now_iso()],
    );
}

fn item_count(conn: &Connection) -> AnyResult<i64> {
    Ok(conn.query_row("SELECT COUNT(*) FROM vault_items", [], |row| row.get(0))?)
}

fn has_setup(conn: &Connection) -> AnyResult<bool> {
    Ok(get_setting(conn, SETTING_PASSWORD_HASH)?.is_some())
}

fn current_key(state: &AppState) -> AnyResult<[u8; 32]> {
    let guard = state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))?;
    guard.ok_or_else(|| anyhow!("Kasa kilitli. Önce ana parola ile giriş yap."))
}

fn generate_b64_salt() -> String {
    let mut salt_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut salt_bytes);
    B64.encode(salt_bytes)
}

fn derive_key(master_password: &str, salt_b64: &str) -> AnyResult<[u8; 32]> {
    let salt = B64.decode(salt_b64).context("Salt çözülemedi.")?;
    let mut key = [0u8; 32];
    secure_argon2()
        .hash_password_into(master_password.as_bytes(), &salt, &mut key)
        .map_err(|err| anyhow!("Anahtar türetilemedi: {err}"))?;
    Ok(key)
}

fn hash_master_password(master_password: &str) -> AnyResult<String> {
    let mut rng = RandOsRng;
    let salt_string = SaltString::generate(&mut rng);
    Ok(secure_argon2()
        .hash_password(master_password.as_bytes(), &salt_string)
        .map_err(|err| anyhow!("Ana parola hashlenemedi: {err}"))?
        .to_string())
}

fn verify_master_password(conn: &Connection, master_password: &str) -> AnyResult<String> {
    let password_hash = get_setting(conn, SETTING_PASSWORD_HASH)?.ok_or_else(|| anyhow!("Kasa henüz kurulmamış."))?;
    let parsed_hash = PasswordHash::new(&password_hash)
        .map_err(|err| anyhow!("Kayıtlı parola hash'i okunamadı: {err}"))?;
    secure_argon2()
        .verify_password(master_password.as_bytes(), &parsed_hash)
        .map_err(|_| anyhow!("Ana parola hatalı."))?;
    get_setting(conn, SETTING_VAULT_SALT)?.ok_or_else(|| anyhow!("Kasa salt değeri bulunamadı."))
}

fn encrypt_payload(key: &[u8; 32], payload: &VaultItemPayload) -> AnyResult<(String, String)> {
    let mut plaintext = serde_json::to_vec(payload)?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|_| anyhow!("Şifreleme başarısız oldu."))?;
    plaintext.zeroize();

    Ok((B64.encode(nonce_bytes), B64.encode(ciphertext)))
}

fn decrypt_payload(key: &[u8; 32], nonce_b64: &str, ciphertext_b64: &str) -> AnyResult<VaultItemPayload> {
    let nonce_bytes = B64.decode(nonce_b64).context("Nonce çözülemedi.")?;
    if nonce_bytes.len() != 12 {
        return Err(anyhow!("Nonce uzunluğu geçersiz."));
    }
    let ciphertext = B64.decode(ciphertext_b64).context("Şifreli veri çözülemedi.")?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let mut plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
        .map_err(|_| anyhow!("Kayıt çözülemedi. Ana parola hatalı olabilir veya veri bozulmuş olabilir."))?;
    let payload = serde_json::from_slice(&plaintext)?;
    plaintext.zeroize();
    Ok(payload)
}

fn normalize_input(input: VaultItemInput) -> AnyResult<VaultItemPayload> {
    let title = input.title.trim().to_string();
    let item_type = input.item_type.trim().to_string();
    let secret = input.secret;

    if title.is_empty() {
        return Err(anyhow!("Başlık boş olamaz."));
    }
    if secret.is_empty() {
        return Err(anyhow!("Gizli alan boş olamaz."));
    }

    Ok(VaultItemPayload {
        title,
        item_type: if item_type.is_empty() { "login".to_string() } else { item_type },
        username: clean_optional(input.username),
        secret,
        url: clean_optional(input.url),
        notes: clean_optional(input.notes),
        tags: input
            .tags
            .into_iter()
            .map(|tag| tag.trim().to_string())
            .filter(|tag| !tag.is_empty())
            .collect(),
        favorite: input.favorite,
        expires_at: clean_optional(input.expires_at),
    })
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn summary_from_payload(id: i64, payload: VaultItemPayload, created_at: String, updated_at: String) -> VaultItemSummary {
    let mut secret = payload.secret;
    let strength_score = analyze_password_internal(&secret).score;
    secret.zeroize();
    VaultItemSummary {
        id,
        title: payload.title,
        item_type: payload.item_type,
        username: payload.username,
        url: payload.url,
        notes: payload.notes,
        tags: payload.tags,
        favorite: payload.favorite,
        expires_at: payload.expires_at,
        created_at,
        updated_at,
        strength_score,
    }
}

fn full_from_payload(id: i64, payload: VaultItemPayload, created_at: String, updated_at: String) -> VaultItemFull {
    let strength_score = analyze_password_internal(&payload.secret).score;
    VaultItemFull {
        id,
        title: payload.title,
        item_type: payload.item_type,
        username: payload.username,
        secret: payload.secret,
        url: payload.url,
        notes: payload.notes,
        tags: payload.tags,
        favorite: payload.favorite,
        expires_at: payload.expires_at,
        created_at,
        updated_at,
        strength_score,
    }
}

fn load_row(conn: &Connection, id: i64) -> AnyResult<EncryptedRow> {
    conn.query_row(
        "SELECT id, nonce, ciphertext, created_at, updated_at FROM vault_items WHERE id = ?1",
        params![id],
        |row| {
            Ok(EncryptedRow {
                id: row.get(0)?,
                nonce: row.get(1)?,
                ciphertext: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| anyhow!("Kayıt bulunamadı."))
}

fn load_all_rows(conn: &Connection) -> AnyResult<Vec<EncryptedRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, nonce, ciphertext, created_at, updated_at FROM vault_items ORDER BY updated_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(EncryptedRow {
            id: row.get(0)?,
            nonce: row.get(1)?,
            ciphertext: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

fn build_security_report(rows: &[VaultItemSummary], secrets: &[String]) -> SecurityReport {
    let item_count = rows.len();
    let weak_count = rows.iter().filter(|item| item.strength_score < 60).count();
    let today = today_iso_date();
    let expired_count = rows
        .iter()
        .filter(|item| item.expires_at.as_deref().is_some_and(|date| date < today.as_str()))
        .count();

    let mut seen: HashMap<&str, usize> = HashMap::new();
    for secret in secrets {
        *seen.entry(secret.as_str()).or_insert(0) += 1;
    }
    let reused_count = seen.values().filter(|count| **count > 1).map(|count| count - 1).sum();
    let average_score = if item_count == 0 {
        100
    } else {
        (rows.iter().map(|item| item.strength_score as usize).sum::<usize>() / item_count) as u8
    };

    let mut security_score = average_score;
    security_score = security_score.saturating_sub((weak_count as u8).saturating_mul(8));
    security_score = security_score.saturating_sub((reused_count as u8).saturating_mul(10));
    security_score = security_score.saturating_sub((expired_count as u8).saturating_mul(6));
    security_score = security_score.max(10);

    let mut recommendations = Vec::new();
    if weak_count > 0 {
        recommendations.push(format!("{weak_count} zayıf parola var. Bu kayıtlar için 18+ karakterli benzersiz parola üret."));
    }
    if reused_count > 0 {
        recommendations.push(format!("{reused_count} kayıt aynı gizli değeri tekrar kullanıyor. Her hesap için benzersiz parola kullan."));
    }
    if expired_count > 0 {
        recommendations.push(format!("{expired_count} kayıt için rotasyon tarihi geçmiş. Bu parolaları yenile."));
    }
    if item_count == 0 {
        recommendations.push("Kasa boş. İlk kayıtlarını eklerken etiket ve rotasyon tarihi kullan.".to_string());
    }
    if recommendations.is_empty() {
        recommendations.push("Kasa sağlıklı görünüyor. Otomatik kilit ve güçlü ana parola politikasını koru.".to_string());
    }

    SecurityReport {
        item_count,
        weak_count,
        reused_count,
        expired_count,
        average_score,
        security_score,
        recommendations,
    }
}

#[tauri::command]
fn app_status(state: State<'_, AppState>) -> std::result::Result<AppStatus, String> {
    map_err((|| {
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let setup_required = !has_setup(&conn)?;
        let unlocked = state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))?.is_some();
        Ok(AppStatus {
            setup_required,
            unlocked,
            item_count: item_count(&conn)?,
            version: env!("CARGO_PKG_VERSION").to_string(),
            db_path: state.db_path.display().to_string(),
        })
    })())
}

#[tauri::command]
fn setup_vault(state: State<'_, AppState>, mut master_password: String) -> std::result::Result<AppStatus, String> {
    map_err((|| {
        if master_password.chars().count() < 12 {
            return Err(anyhow!("Ana parola en az 12 karakter olmalı."));
        }

        let password_hash = hash_master_password(&master_password)?;
        let salt_b64 = generate_b64_salt();
        let key = derive_key(&master_password, &salt_b64)?;
        master_password.zeroize();

        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        if has_setup(&conn)? {
            return Err(anyhow!("Kasa zaten kurulmuş."));
        }
        set_setting(&conn, SETTING_PASSWORD_HASH, &password_hash)?;
        set_setting(&conn, SETTING_VAULT_SALT, &salt_b64)?;
        set_setting(&conn, SETTING_SCHEMA_VERSION, SCHEMA_VERSION)?;
        write_audit(&conn, "vault.setup", Some("Vault initialized"));

        *state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))? = Some(key);

        Ok(AppStatus {
            setup_required: false,
            unlocked: true,
            item_count: item_count(&conn)?,
            version: env!("CARGO_PKG_VERSION").to_string(),
            db_path: state.db_path.display().to_string(),
        })
    })())
}

#[tauri::command]
fn unlock_vault(state: State<'_, AppState>, mut master_password: String) -> std::result::Result<SessionInfo, String> {
    map_err((|| {
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let salt_b64 = match verify_master_password(&conn, &master_password) {
            Ok(salt) => salt,
            Err(err) => {
                write_audit(&conn, "vault.unlock_failed", Some("Invalid master password"));
                return Err(err);
            }
        };

        let key = derive_key(&master_password, &salt_b64)?;
        master_password.zeroize();
        *state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))? = Some(key);
        write_audit(&conn, "vault.unlock", Some("Vault unlocked"));

        Ok(SessionInfo {
            unlocked: true,
            item_count: item_count(&conn)?,
        })
    })())
}

#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> std::result::Result<(), String> {
    map_err((|| {
        let mut guard = state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))?;
        if let Some(mut key) = guard.take() {
            key.zeroize();
        }
        if let Ok(conn) = state.conn.lock() {
            write_audit(&conn, "vault.lock", Some("Vault locked"));
        }
        Ok(())
    })())
}

#[tauri::command]
fn list_items(state: State<'_, AppState>) -> std::result::Result<Vec<VaultItemSummary>, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let encrypted_rows = load_all_rows(&conn)?;
        let mut items = Vec::new();
        for row in encrypted_rows {
            let payload = decrypt_payload(&key, &row.nonce, &row.ciphertext)?;
            items.push(summary_from_payload(row.id, payload, row.created_at, row.updated_at));
        }
        key.zeroize();
        Ok(items)
    })())
}

#[tauri::command]
fn create_item(state: State<'_, AppState>, input: VaultItemInput) -> std::result::Result<VaultItemSummary, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let payload = normalize_input(input)?;
        let (nonce, ciphertext) = encrypt_payload(&key, &payload)?;
        let created_at = now_iso();
        let updated_at = created_at.clone();
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        conn.execute(
            "INSERT INTO vault_items(nonce, ciphertext, created_at, updated_at) VALUES(?1, ?2, ?3, ?4)",
            params![nonce, ciphertext, created_at, updated_at],
        )?;
        let id = conn.last_insert_rowid();
        write_audit(&conn, "item.create", Some(&format!("Item #{id} created")));
        key.zeroize();
        Ok(summary_from_payload(id, payload, created_at, updated_at))
    })())
}

#[tauri::command]
fn update_item(state: State<'_, AppState>, id: i64, input: VaultItemInput) -> std::result::Result<VaultItemSummary, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let payload = normalize_input(input)?;
        let (nonce, ciphertext) = encrypt_payload(&key, &payload)?;
        let updated_at = now_iso();
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let created_at: String = conn
            .query_row("SELECT created_at FROM vault_items WHERE id = ?1", params![id], |row| row.get(0))
            .optional()?
            .ok_or_else(|| anyhow!("Kayıt bulunamadı."))?;
        conn.execute(
            "UPDATE vault_items SET nonce = ?1, ciphertext = ?2, updated_at = ?3 WHERE id = ?4",
            params![nonce, ciphertext, updated_at, id],
        )?;
        write_audit(&conn, "item.update", Some(&format!("Item #{id} updated")));
        key.zeroize();
        Ok(summary_from_payload(id, payload, created_at, updated_at))
    })())
}

#[tauri::command]
fn delete_item(state: State<'_, AppState>, id: i64) -> std::result::Result<(), String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let affected = conn.execute("DELETE FROM vault_items WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(anyhow!("Kayıt bulunamadı."));
        }
        write_audit(&conn, "item.delete", Some(&format!("Item #{id} deleted")));
        key.zeroize();
        Ok(())
    })())
}

#[tauri::command]
fn reveal_item(state: State<'_, AppState>, id: i64) -> std::result::Result<VaultItemFull, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let row = load_row(&conn, id)?;
        let payload = decrypt_payload(&key, &row.nonce, &row.ciphertext)?;
        write_audit(&conn, "item.reveal", Some(&format!("Item #{id} revealed")));
        key.zeroize();
        Ok(full_from_payload(row.id, payload, row.created_at, row.updated_at))
    })())
}

#[tauri::command]
fn security_report(state: State<'_, AppState>) -> std::result::Result<SecurityReport, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let encrypted_rows = load_all_rows(&conn)?;
        let mut rows = Vec::new();
        let mut secrets = Vec::new();
        for row in encrypted_rows {
            let payload = decrypt_payload(&key, &row.nonce, &row.ciphertext)?;
            secrets.push(payload.secret.clone());
            rows.push(summary_from_payload(row.id, payload, row.created_at, row.updated_at));
        }
        let report = build_security_report(&rows, &secrets);
        for secret in &mut secrets {
            secret.zeroize();
        }
        key.zeroize();
        Ok(report)
    })())
}

#[tauri::command]
fn list_audit_events(state: State<'_, AppState>, limit: Option<i64>) -> std::result::Result<Vec<AuditEvent>, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        key.zeroize();
        let limit = limit.unwrap_or(30).clamp(1, 100);
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let mut stmt = conn.prepare(
            "SELECT id, action, detail, created_at FROM audit_events ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(AuditEvent {
                id: row.get(0)?,
                action: row.get(1)?,
                detail: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    })())
}

#[tauri::command]
fn change_master_password(
    state: State<'_, AppState>,
    mut current_password: String,
    mut new_password: String,
) -> std::result::Result<SessionInfo, String> {
    map_err((|| {
        if new_password.chars().count() < 12 {
            return Err(anyhow!("Yeni ana parola en az 12 karakter olmalı."));
        }
        if current_password == new_password {
            return Err(anyhow!("Yeni ana parola mevcut parola ile aynı olamaz."));
        }

        let mut conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let old_salt = verify_master_password(&conn, &current_password)?;
        let mut old_key = derive_key(&current_password, &old_salt)?;

        let encrypted_rows = load_all_rows(&conn)?;
        let mut decrypted_rows = Vec::new();
        for row in encrypted_rows {
            let payload = decrypt_payload(&old_key, &row.nonce, &row.ciphertext)?;
            decrypted_rows.push((row.id, payload));
        }

        let new_hash = hash_master_password(&new_password)?;
        let new_salt = generate_b64_salt();
        let mut new_key = derive_key(&new_password, &new_salt)?;
        current_password.zeroize();
        new_password.zeroize();

        let tx = conn.transaction()?;
        set_setting_tx(&tx, SETTING_PASSWORD_HASH, &new_hash)?;
        set_setting_tx(&tx, SETTING_VAULT_SALT, &new_salt)?;
        for (id, mut payload) in decrypted_rows {
            let (nonce, ciphertext) = encrypt_payload(&new_key, &payload)?;
            payload.secret.zeroize();
            tx.execute(
                "UPDATE vault_items SET nonce = ?1, ciphertext = ?2, updated_at = ?3 WHERE id = ?4",
                params![nonce, ciphertext, now_iso(), id],
            )?;
        }
        tx.commit()?;
        write_audit(&conn, "vault.master_password_changed", Some("All items re-encrypted"));

        old_key.zeroize();
        *state.key.lock().map_err(|_| anyhow!("Anahtar kilidi alınamadı."))? = Some(new_key);
        new_key.zeroize();

        Ok(SessionInfo {
            unlocked: true,
            item_count: item_count(&conn)?,
        })
    })())
}

#[tauri::command]
fn export_encrypted_backup(state: State<'_, AppState>) -> std::result::Result<String, String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        key.zeroize();
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        let rows = load_all_rows(&conn)?
            .into_iter()
            .map(|row| BackupRow {
                id: row.id,
                nonce: row.nonce,
                ciphertext: row.ciphertext,
                created_at: row.created_at,
                updated_at: row.updated_at,
            })
            .collect();
        let backup = BackupDocument {
            app: "VaultForge".to_string(),
            backup_version: 1,
            exported_at: now_iso(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            password_hash: get_setting(&conn, SETTING_PASSWORD_HASH)?.ok_or_else(|| anyhow!("Parola hash'i bulunamadı."))?,
            vault_salt: get_setting(&conn, SETTING_VAULT_SALT)?.ok_or_else(|| anyhow!("Vault salt bulunamadı."))?,
            rows,
            warning: "This backup contains encrypted records only. It still must be stored privately because it enables offline brute-force attempts against the master password.".to_string(),
        };
        write_audit(&conn, "vault.backup_export", Some("Encrypted backup JSON generated"));
        Ok(serde_json::to_string_pretty(&backup)?)
    })())
}

#[tauri::command]
fn compact_database(state: State<'_, AppState>) -> std::result::Result<(), String> {
    map_err((|| {
        let mut key = current_key(&state)?;
        key.zeroize();
        let conn = state.conn.lock().map_err(|_| anyhow!("Veritabanı kilidi alınamadı."))?;
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")?;
        write_audit(&conn, "vault.compact", Some("SQLite WAL checkpoint and VACUUM completed"));
        Ok(())
    })())
}

#[tauri::command]
fn generate_password(options: PasswordOptions) -> std::result::Result<String, String> {
    map_err((|| {
        if options.length < 8 || options.length > 128 {
            return Err(anyhow!("Parola uzunluğu 8 ile 128 arasında olmalı."));
        }

        const LOWER: &[char] = &['a','b','c','d','e','f','g','h','j','k','m','n','p','q','r','s','t','u','v','w','x','y','z'];
        const UPPER: &[char] = &['A','B','C','D','E','F','G','H','J','K','M','N','P','Q','R','S','T','U','V','W','X','Y','Z'];
        const NUMBERS: &[char] = &['2','3','4','5','6','7','8','9'];
        const SYMBOLS: &[char] = &['!','@','#','$','%','^','&','*','-','_','+','=','?','~'];

        let mut pools: Vec<&[char]> = Vec::new();
        if options.lowercase { pools.push(LOWER); }
        if options.uppercase { pools.push(UPPER); }
        if options.numbers { pools.push(NUMBERS); }
        if options.symbols { pools.push(SYMBOLS); }

        if pools.is_empty() {
            return Err(anyhow!("En az bir karakter grubu seçilmeli."));
        }
        if options.length < pools.len() {
            return Err(anyhow!("Uzunluk, seçilen karakter grubu sayısından küçük olamaz."));
        }

        let mut rng = RandOsRng;
        let mut chars: Vec<char> = Vec::new();
        let all: Vec<char> = pools.iter().flat_map(|pool| pool.iter().copied()).collect();

        for pool in &pools {
            let ch = pool.choose(&mut rng).ok_or_else(|| anyhow!("Karakter havuzu boş."))?;
            chars.push(*ch);
        }

        while chars.len() < options.length {
            let idx = rng.gen_range(0..all.len());
            chars.push(all[idx]);
        }

        chars.shuffle(&mut rng);
        Ok(chars.into_iter().collect())
    })())
}

#[tauri::command]
fn analyze_password(password: String) -> PasswordAnalysis {
    analyze_password_internal(&password)
}

#[tauri::command]
fn database_path(state: State<'_, AppState>) -> String {
    state.db_path.display().to_string()
}

fn analyze_password_internal(password: &str) -> PasswordAnalysis {
    let len = password.chars().count();
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_number = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_ascii_alphanumeric());
    let unique = password.chars().collect::<std::collections::HashSet<_>>().len();

    let mut score = 0u8;
    score = score.saturating_add((len.min(40) as u8).saturating_mul(2));
    if len >= 12 { score = score.saturating_add(8); }
    if len >= 16 { score = score.saturating_add(8); }
    if len >= 24 { score = score.saturating_add(8); }
    if has_lower { score = score.saturating_add(6); }
    if has_upper { score = score.saturating_add(6); }
    if has_number { score = score.saturating_add(6); }
    if has_symbol { score = score.saturating_add(10); }
    if unique >= len.saturating_div(2).max(1) { score = score.saturating_add(8); }

    let lower = password.to_lowercase();
    let common_fragments = [
        "password", "qwerty", "admin", "1234", "1111", "0000", "ahmethan", "vault", "secret", "parola",
    ];
    let mut suggestions = Vec::new();

    if len < 12 {
        score = score.saturating_sub(30);
        suggestions.push("En az 12-16 karakter kullan.".to_string());
    }
    if len >= 12 && len < 18 {
        suggestions.push("Kritik hesaplarda 18+ karakter daha güvenli olur.".to_string());
    }
    if !(has_lower && has_upper && has_number) {
        score = score.saturating_sub(12);
        suggestions.push("Küçük/büyük harf ve sayı kombinasyonu ekle.".to_string());
    }
    if !has_symbol {
        suggestions.push("Sembol eklemek tahmin edilmesini zorlaştırır.".to_string());
    }
    if common_fragments.iter().any(|fragment| lower.contains(fragment)) {
        score = score.saturating_sub(25);
        suggestions.push("Yaygın kelime veya kişisel ifade kullanma.".to_string());
    }
    if unique <= 4 && len >= 8 {
        score = score.saturating_sub(25);
        suggestions.push("Tekrarlanan karakterleri azalt.".to_string());
    }

    let score = score.min(100);
    let label = match score {
        85..=100 => "Güçlü",
        60..=84 => "Orta",
        _ => "Zayıf",
    }
    .to_string();

    PasswordAnalysis { score, label, suggestions }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .context("Uygulama veri klasörü bulunamadı.")?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("vaultforge.sqlite3");
            let conn = Connection::open(&db_path)?;
            init_database(&conn)?;
            app.manage(AppState::new(conn, db_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_status,
            setup_vault,
            unlock_vault,
            lock_vault,
            list_items,
            create_item,
            update_item,
            delete_item,
            reveal_item,
            security_report,
            list_audit_events,
            change_master_password,
            export_encrypted_backup,
            compact_database,
            generate_password,
            analyze_password,
            database_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running VaultForge");
}
