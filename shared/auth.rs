use std::fmt;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use qrcode::{Color, QrCode};
use ring::aead::{self, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::hmac;
use ring::pbkdf2;
use ring::rand::{SecureRandom as _, SystemRandom};
use serde::{Deserialize, Serialize};

use crate::domain::{AuthSession, UserAccount};

/// Versions before 0.17 created an account with this password in every new database. It is public,
/// so it is refused from other computers and whoever still uses it is asked to change it.
pub const OLD_PUBLIC_PASSWORD: &str = "alex123";
/// Work factor of new password hashes. An account hashed with fewer is hashed again the next time
/// it signs in.
pub const USER_PASSWORD_ITERATIONS: u32 = 600_000;
/// Backup codes are random, not chosen by a person, and up to five are checked per attempt, so
/// they keep a lighter work factor.
pub const BACKUP_CODE_ITERATIONS: u32 = 100_000;
/// The longest wait after repeated wrong passwords or codes.
pub const MAX_RETRY_WAIT_SECS: u64 = 60;
pub const USERNAME_MIN_LEN: usize = 4;
pub const USERNAME_MAX_LEN: usize = 16;
pub const PASSWORD_MIN_LEN: usize = 6;
pub const STRONG_PASSWORD_MIN_LEN: usize = 8;
pub const PASSWORD_MAX_LEN: usize = 64;
pub const BACKUP_CODE_COUNT: usize = 5;
pub const TOTP_PERIOD_SECS: u64 = 30;
pub const TOTP_DIGITS: u32 = 6;
pub const TOTP_WINDOW_STEPS: i64 = 1;
pub const TOTP_ISSUER: &str = "DoClip";

const BACKUP_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const BASE32_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const SAVED_LOGIN_AAD: &[u8] = b"doclip-saved-login-v1";

/// Locally remembered login credentials (encrypted at rest using AES-256-GCM).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedLogin {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for SavedLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SavedLogin")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

/// Offline 2FA (RFC 6238 TOTP) enrollment bundle with QR code data for Google Authenticator.
#[derive(Clone, Serialize, Deserialize)]
pub struct TotpSetup {
    pub secret_base32: String,
    pub formatted_secret: String,
    pub otpauth_uri: String,
    pub qr_svg: String,
    pub qr_width: usize,
    pub qr_modules: Vec<bool>,
}

impl fmt::Debug for TotpSetup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TotpSetup")
            .field("secret_base32", &"[REDACTED]")
            .field("qr_width", &self.qr_width)
            .finish()
    }
}

/// Seconds to wait after `failures` wrong passwords or codes in a row.
#[must_use]
pub const fn wait_after_failures(failures: u32) -> u64 {
    match failures {
        0..=4 => 0,
        5 => 5,
        6 => 10,
        7 => 20,
        8 => 40,
        _ => MAX_RETRY_WAIT_SECS,
    }
}

/// Failures in a row of one account, and when it may be tried again (unix seconds).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Attempts {
    pub failures: u32,
    pub retry_after: u64,
}

impl Attempts {
    /// The state after one more attempt, counted as failed until it proves otherwise.
    ///
    /// # Errors
    /// Returns the seconds still to wait, and counts nothing, while a wait is running.
    pub fn count(self, now: u64) -> Result<Self, u64> {
        let wait = self.retry_after.saturating_sub(now);
        // A wait longer than the longest one means the clock moved back: it must not hold the
        // account.
        if wait > 0 && wait <= MAX_RETRY_WAIT_SECS {
            return Err(wait);
        }
        let failures = self.failures.saturating_add(1);
        // Zero, not `now`, when there is no wait: a clock stepped back a little must not make one.
        let retry_after = match wait_after_failures(failures) {
            0 => 0,
            wait => now.saturating_add(wait),
        };
        Ok(Self {
            failures,
            retry_after,
        })
    }
}

/// The current time in seconds since 1970.
#[must_use]
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Spends the time of a password check of `iterations`, so that a refusal does not tell by its
/// speed whether there was anything to check.
pub fn spend_pbkdf2_time(iterations: u32) {
    let Some(iterations) = NonZeroU32::new(iterations) else {
        return;
    };
    let mut digest = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        &[0u8; 16],
        b"no secret to check",
        &mut digest,
    );
    std::hint::black_box(digest);
}

/// Live checklist of strong password requirements for user registration and recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordStrengthChecks {
    pub min_len: bool,
    pub has_upper: bool,
    pub has_lower: bool,
    pub has_digit: bool,
    pub has_special: bool,
}

impl PasswordStrengthChecks {
    /// Returns `true` only when every single strong-password requirement is satisfied.
    #[must_use]
    pub const fn is_strong(self) -> bool {
        self.min_len && self.has_upper && self.has_lower && self.has_digit && self.has_special
    }
}

/// Evaluates each strong-password rule independently so UIs can show live per-rule checks.
#[must_use]
pub fn evaluate_password_strength(password: &str) -> PasswordStrengthChecks {
    let mut has_upper = false;
    let mut has_lower = false;
    let mut has_digit = false;
    let mut has_special = false;
    for ch in password.chars() {
        if ch.is_ascii_uppercase() {
            has_upper = true;
        } else if ch.is_ascii_lowercase() {
            has_lower = true;
        } else if ch.is_ascii_digit() {
            has_digit = true;
        } else if !ch.is_whitespace() {
            has_special = true;
        }
    }
    PasswordStrengthChecks {
        min_len: password.chars().count() >= STRONG_PASSWORD_MIN_LEN,
        has_upper,
        has_lower,
        has_digit,
        has_special,
    }
}

/// Validates a strong password (`8..=64` chars, >= 1 uppercase, >= 1 lowercase, >= 1 digit, >= 1 special char).
///
/// # Errors
/// Returns a clear message listing what is missing when the password is not strong enough.
pub fn validate_strong_password(password: &str) -> Result<(), String> {
    let len = password.chars().count();
    if len > PASSWORD_MAX_LEN {
        return Err(format!(
            "Password must be at most {PASSWORD_MAX_LEN} characters."
        ));
    }
    let c = evaluate_password_strength(password);
    if !c.min_len {
        return Err(format!(
            "Password must be at least {STRONG_PASSWORD_MIN_LEN} characters."
        ));
    }
    if !c.has_upper {
        return Err("Password must contain at least 1 uppercase letter (A-Z).".into());
    }
    if !c.has_lower {
        return Err("Password must contain at least 1 lowercase letter (a-z).".into());
    }
    if !c.has_digit {
        return Err("Password must contain at least 1 number (0-9).".into());
    }
    if !c.has_special {
        return Err("Password must contain at least 1 special character (!@#$...).".into());
    }
    Ok(())
}

/// Hashes a strong password after enforcing all strong-password requirements.
///
/// # Errors
/// Returns an error if any strong-password rule fails or OS CSPRNG fails.
pub fn hash_strong_password(password: &str) -> Result<(u32, Vec<u8>, Vec<u8>), String> {
    validate_strong_password(password)?;
    hash_password(password)
}

/// Normalizes a backup code entered by the user (uppercase, stripping spaces and dashes).
#[must_use]
pub fn normalize_backup_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Generates 5 cryptographically random backup recovery codes formatted as `XXXX-XXXX`.
///
/// # Errors
/// Returns an error if the OS CSPRNG fails.
pub fn generate_backup_codes() -> Result<Vec<String>, String> {
    let rng = SystemRandom::new();
    let mut codes = Vec::with_capacity(BACKUP_CODE_COUNT);
    for _ in 0..BACKUP_CODE_COUNT {
        let mut raw = [0u8; 8];
        rng.fill(&mut raw)
            .map_err(|_| "Failed to generate cryptographic backup codes.".to_string())?;
        let mut s = String::with_capacity(9);
        for (idx, b) in raw.iter().enumerate() {
            if idx == 4 {
                s.push('-');
            }
            let ch = BACKUP_ALPHABET[usize::from(*b) % BACKUP_ALPHABET.len()] as char;
            s.push(ch);
        }
        codes.push(s);
    }
    Ok(codes)
}

/// Hashes a single backup code with PBKDF2-HMAC-SHA256 for secure at-rest storage in SQLite.
///
/// # Errors
/// Returns an error if the code is empty or OS CSPRNG fails.
pub fn hash_backup_code(raw_code: &str) -> Result<(u32, Vec<u8>, Vec<u8>), String> {
    let normalized = normalize_backup_code(raw_code);
    if normalized.len() < 6 {
        return Err("Backup code is invalid.".into());
    }
    let rng = SystemRandom::new();
    let mut salt = [0u8; 16];
    rng.fill(&mut salt)
        .map_err(|_| "Failed to generate salt for backup code.".to_string())?;
    let mut digest = [0u8; 32];
    let iterations = NonZeroU32::new(BACKUP_CODE_ITERATIONS).ok_or("Invalid PBKDF2 iterations")?;
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        &salt,
        normalized.as_bytes(),
        &mut digest,
    );
    Ok((BACKUP_CODE_ITERATIONS, salt.to_vec(), digest.to_vec()))
}

/// Verifies a user-supplied backup code against a stored PBKDF2 hash.
#[must_use]
pub fn verify_backup_code(iterations: u32, salt: &[u8], digest: &[u8], raw_code: &str) -> bool {
    let normalized = normalize_backup_code(raw_code);
    if normalized.is_empty() {
        return false;
    }
    verify_pbkdf2(iterations, salt, digest, &normalized)
}

/// Returns `true` unless the build explicitly opted into `AUTH_ENABLED=false`.
#[must_use]
pub fn enabled() -> bool {
    option_env!("AUTH_ENABLED") != Some("false")
}

/// Normalizes a live username input to lowercase ASCII alphanumeric + `_` / `-`.
#[must_use]
pub fn sanitize_username_input(raw: &str) -> String {
    raw.chars()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-')
        .take(USERNAME_MAX_LEN)
        .collect()
}

/// Validates a username for account creation.
///
/// # Errors
/// Returns a Portuguese error message when the username is empty or outside allowed rules.
pub fn validate_username(raw: &str) -> Result<String, String> {
    let username = raw.trim().to_ascii_lowercase();
    if username.is_empty() {
        return Err("Informe o nome de usuário.".into());
    }
    if !(USERNAME_MIN_LEN..=USERNAME_MAX_LEN).contains(&username.len()) {
        return Err(format!(
            "Usuário deve ter entre {USERNAME_MIN_LEN} e {USERNAME_MAX_LEN} caracteres."
        ));
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err("Usuário deve conter apenas letras minúsculas, números, _ ou -.".into());
    }
    Ok(username)
}

/// Validates password length (`6..=64` characters).
///
/// # Errors
/// Returns a Portuguese error message when password length is out of bounds.
pub fn validate_password(password: &str) -> Result<(), String> {
    let len = password.chars().count();
    if !(PASSWORD_MIN_LEN..=PASSWORD_MAX_LEN).contains(&len) {
        return Err(format!(
            "Senha deve ter entre {PASSWORD_MIN_LEN} e {PASSWORD_MAX_LEN} caracteres."
        ));
    }
    Ok(())
}

/// Hashes a password with PBKDF2-HMAC-SHA256 and a fresh 16-byte random salt.
///
/// # Errors
/// Returns a Portuguese error if validation or OS CSPRNG fails.
pub fn hash_password(password: &str) -> Result<(u32, Vec<u8>, Vec<u8>), String> {
    validate_password(password)?;
    let rng = SystemRandom::new();
    let mut salt = [0u8; 16];
    rng.fill(&mut salt)
        .map_err(|_| "Falha ao gerar salt criptográfico para a senha.".to_string())?;
    let mut digest = [0u8; 32];
    let iterations =
        NonZeroU32::new(USER_PASSWORD_ITERATIONS).ok_or("Iterações PBKDF2 inválidas")?;
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        &salt,
        password.as_bytes(),
        &mut digest,
    );
    Ok((USER_PASSWORD_ITERATIONS, salt.to_vec(), digest.to_vec()))
}

/// Verifies a plaintext password against a stored PBKDF2-HMAC-SHA256 hash.
#[must_use]
pub fn verify_pbkdf2(iterations: u32, salt: &[u8], digest: &[u8], password: &str) -> bool {
    let Some(iters) = NonZeroU32::new(iterations) else {
        return false;
    };
    if salt.is_empty() || digest.is_empty() {
        return false;
    }
    pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iters,
        salt,
        password.as_bytes(),
        digest,
    )
    .is_ok()
}

/// Authenticates credentials against SQLite user accounts.
#[must_use]
pub fn authenticate_with_users(
    username: &str,
    password: &str,
    users: &[UserAccount],
) -> Option<AuthSession> {
    let normalized = username.trim().to_ascii_lowercase();
    if normalized.is_empty() || password.is_empty() {
        return None;
    }

    for user in users {
        if normalized == user.username.trim().to_ascii_lowercase()
            && verify_pbkdf2(user.iterations, &user.salt, &user.digest, password)
        {
            return Some(AuthSession {
                username: user.username.clone(),
                is_admin: user.is_admin,
                session_version: 0,
                default_password: password == OLD_PUBLIC_PASSWORD,
            });
        }
    }

    None
}

/// Encodes bytes as lowercase hexadecimal.
#[must_use]
pub fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Decodes a hexadecimal string into raw bytes.
///
/// # Errors
/// Returns an error if the hex length is odd or contains non-hex characters.
pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let clean = hex.trim();
    if !clean.len().is_multiple_of(2) {
        return Err("String hexadecimal com tamanho ímpar.".into());
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    for idx in (0..clean.len()).step_by(2) {
        let byte = u8::from_str_radix(&clean[idx..idx + 2], 16)
            .map_err(|_| format!("Caractere hexadecimal inválido na posição {idx}."))?;
        out.push(byte);
    }
    Ok(out)
}

/// Encodes raw bytes as uppercase RFC 4648 Base32 without `=` padding (Google Authenticator standard).
#[must_use]
pub fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &b in bytes {
        buffer = (buffer << 8) | u32::from(b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let idx = ((buffer >> bits) & 0x1F) as usize;
            out.push(BASE32_ALPHABET[idx] as char);
        }
    }
    if bits > 0 {
        let idx = ((buffer << (5 - bits)) & 0x1F) as usize;
        out.push(BASE32_ALPHABET[idx] as char);
    }
    out
}

/// Decodes an RFC 4648 Base32 string (ignoring spaces, dashes, and trailing `=` padding).
///
/// # Errors
/// Returns an error if the input is empty or contains non-Base32 characters.
pub fn decode_base32(raw: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(raw.len() * 5 / 8);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for ch in raw.chars() {
        if ch.is_whitespace() || ch == '-' || ch == '=' {
            continue;
        }
        let val: u32 = match ch.to_ascii_uppercase() {
            'A'..='Z' => (ch.to_ascii_uppercase() as u8 - b'A') as u32,
            '2'..='7' => (ch as u8 - b'2' + 26) as u32,
            other => return Err(format!("Invalid Base32 character: '{other}'")),
        };
        buffer = (buffer << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    if out.is_empty() {
        return Err("Empty Base32 secret.".into());
    }
    Ok(out)
}

/// Formats a Base32 secret into 4-character groups (`XXXX XXXX ...`) for manual entry.
#[must_use]
pub fn format_base32_grouped(secret: &str) -> String {
    let clean: String = secret
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let mut out = String::with_capacity(clean.len() + clean.len() / 4);
    for (idx, ch) in clean.chars().enumerate() {
        if idx > 0 && idx.is_multiple_of(4) {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// Generates a fresh 160-bit (20-byte) cryptographically random TOTP secret in Base32.
///
/// # Errors
/// Returns an error if the OS CSPRNG fails.
pub fn generate_totp_secret() -> Result<String, String> {
    let rng = SystemRandom::new();
    let mut bytes = [0u8; 20];
    rng.fill(&mut bytes)
        .map_err(|_| "Failed to generate 2FA secret key.".to_string())?;
    Ok(encode_base32(&bytes))
}

fn hotp_code(secret_bytes: &[u8], counter: u64) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret_bytes);
    let tag = hmac::sign(&key, &counter.to_be_bytes());
    let digest = tag.as_ref();
    let offset = usize::from(digest[digest.len() - 1] & 0x0F);
    let binary = u32::from_be_bytes([
        digest[offset] & 0x7F,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]);
    let modulo = 10u32.pow(TOTP_DIGITS);
    format!("{:06}", binary % modulo)
}

/// Computes the 6-digit RFC 6238 TOTP code for `secret_base32` at `unix_secs`.
///
/// # Errors
/// Returns an error if `secret_base32` is not valid Base32.
pub fn totp_code_at(secret_base32: &str, unix_secs: u64) -> Result<String, String> {
    let secret = decode_base32(secret_base32)?;
    let counter = unix_secs / TOTP_PERIOD_SECS;
    Ok(hotp_code(&secret, counter))
}

/// Strips whitespace/hyphens from a user-entered 6-digit TOTP code.
#[must_use]
pub fn sanitize_totp_input(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit())
        .take(TOTP_DIGITS as usize)
        .collect()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verifies a 6-digit RFC 6238 TOTP code at `unix_secs` with ±1 step (`±30s`) clock skew tolerance.
#[must_use]
pub fn verify_totp_code(secret_base32: &str, raw_code: &str, unix_secs: u64) -> bool {
    matching_totp_step(secret_base32, raw_code, unix_secs).is_some()
}

/// The 30-second step `raw_code` was made for, when it is valid at `unix_secs`. Remembering the
/// step is what keeps a code from being used twice.
#[must_use]
pub fn matching_totp_step(secret_base32: &str, raw_code: &str, unix_secs: u64) -> Option<u64> {
    let cleaned: String = raw_code
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if cleaned.len() != TOTP_DIGITS as usize || !cleaned.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secret = decode_base32(secret_base32).ok()?;
    let step = unix_secs / TOTP_PERIOD_SECS;
    (-TOTP_WINDOW_STEPS..=TOTP_WINDOW_STEPS)
        .rev()
        .filter_map(|offset| step.checked_add_signed(offset))
        .find(|&candidate| {
            constant_time_eq(hotp_code(&secret, candidate).as_bytes(), cleaned.as_bytes())
        })
}

/// Verifies a 6-digit RFC 6238 TOTP code against the current system wall-clock time (100% offline).
#[must_use]
pub fn verify_totp_now(secret_base32: &str, raw_code: &str) -> bool {
    let Ok(dur) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return false;
    };
    verify_totp_code(secret_base32, raw_code, dur.as_secs())
}

/// Builds a Google Authenticator-compatible `otpauth://totp/...` URI (100% offline).
#[must_use]
pub fn build_otpauth_uri(username: &str, secret_base32: &str) -> String {
    let clean_user = sanitize_username_input(username);
    let label = if clean_user.is_empty() {
        "user".to_string()
    } else {
        clean_user
    };
    let clean_secret: String = secret_base32
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    format!(
        "otpauth://totp/{TOTP_ISSUER}:{label}?secret={clean_secret}&issuer={TOTP_ISSUER}&algorithm=SHA1&digits={TOTP_DIGITS}&period={TOTP_PERIOD_SECS}"
    )
}

/// Encodes `data` into a square boolean QR code module matrix (`true` = dark module) 100% offline.
///
/// # Errors
/// Returns an error if the payload cannot be encoded into a QR code.
pub fn build_qr_matrix(data: &str) -> Result<(usize, Vec<bool>), String> {
    let code = QrCode::new(data.as_bytes())
        .map_err(|err| format!("Failed to encode offline QR code: {err}"))?;
    let width = code.width();
    let modules = code
        .into_colors()
        .into_iter()
        .map(|c| matches!(c, Color::Dark))
        .collect();
    Ok((width, modules))
}

/// Renders a standalone monochrome SVG QR code with a 4-module white quiet zone (100% offline).
///
/// # Errors
/// Returns an error if the payload cannot be encoded into a QR code.
pub fn render_qr_svg(data: &str) -> Result<String, String> {
    use std::fmt::Write as _;
    let (width, modules) = build_qr_matrix(data)?;
    let quiet = 4usize;
    let total = width + quiet * 2;
    let mut svg = String::with_capacity(modules.len() * 14);
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total} {total}" shape-rendering="crispEdges"><rect width="{total}" height="{total}" fill="#ffffff"/><path fill="#000000" d=""##
    );
    for y in 0..width {
        for x in 0..width {
            if modules[y * width + x] {
                let px = x + quiet;
                let py = y + quiet;
                let _ = write!(svg, "M{px},{py}h1v1h-1z");
            }
        }
    }
    svg.push_str(r#"" /></svg>"#);
    Ok(svg)
}

/// Generates a complete offline 2FA enrollment bundle (secret, `otpauth://` URI, QR matrix + SVG).
///
/// # Errors
/// Returns an error if OS CSPRNG or QR generation fails.
pub fn build_totp_setup(username: &str) -> Result<TotpSetup, String> {
    let secret_base32 = generate_totp_secret()?;
    let formatted_secret = format_base32_grouped(&secret_base32);
    let otpauth_uri = build_otpauth_uri(username, &secret_base32);
    let (qr_width, qr_modules) = build_qr_matrix(&otpauth_uri)?;
    let qr_svg = render_qr_svg(&otpauth_uri)?;
    Ok(TotpSetup {
        secret_base32,
        formatted_secret,
        otpauth_uri,
        qr_svg,
        qr_width,
        qr_modules,
    })
}

/// Path to the local per-installation 256-bit key used to encrypt remembered login credentials.
#[must_use]
pub fn local_key_path_for(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(".doclip_local.key")
}

/// Loads or creates the per-installation 256-bit symmetric key for encrypting saved credentials.
///
/// # Errors
/// Returns an error if the key cannot be generated or written to disk.
pub fn load_or_create_local_key(db_path: &Path) -> Result<[u8; 32], String> {
    let path = local_key_path_for(db_path);
    if let Ok(raw) = std::fs::read_to_string(&path)
        && let Ok(bytes) = decode_hex(raw.trim())
        && bytes.len() == 32
    {
        let mut key = [0u8; 32];
        key.copy_from_slice(&bytes);
        return Ok(key);
    }

    let rng = SystemRandom::new();
    let mut key = [0u8; 32];
    rng.fill(&mut key)
        .map_err(|_| "Failed to generate local encryption key.".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&path, encode_hex(&key))
        .map_err(|err| format!("Failed to persist local encryption key: {err}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(key)
}

/// Encrypts `SavedLogin` with AES-256-GCM and a fresh 96-bit random nonce, returning a hex blob.
///
/// # Errors
/// Returns an error if serialization, CSPRNG, or AEAD sealing fails.
pub fn seal_saved_login(
    key_bytes: &[u8; 32],
    username: &str,
    password: &str,
) -> Result<String, String> {
    let payload = SavedLogin {
        username: username.to_string(),
        password: password.to_string(),
    };
    let mut plaintext = serde_json::to_vec(&payload)
        .map_err(|err| format!("Failed to serialize saved login: {err}"))?;

    let rng = SystemRandom::new();
    let mut nonce_bytes = [0u8; 12];
    rng.fill(&mut nonce_bytes)
        .map_err(|_| "Failed to generate encryption nonce.".to_string())?;

    let unbound = UnboundKey::new(&aead::AES_256_GCM, key_bytes)
        .map_err(|_| "Failed to initialize AES-256-GCM key.".to_string())?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    key.seal_in_place_append_tag(nonce, Aad::from(SAVED_LOGIN_AAD), &mut plaintext)
        .map_err(|_| "Failed to encrypt saved credentials.".to_string())?;

    let mut out = Vec::with_capacity(12 + plaintext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&plaintext);
    Ok(encode_hex(&out))
}

/// Decrypts a hex blob created by [`seal_saved_login`]. Returns `None` if tampered or unreadable.
#[must_use]
pub fn open_saved_login(key_bytes: &[u8; 32], blob_hex: &str) -> Option<SavedLogin> {
    let raw = decode_hex(blob_hex).ok()?;
    if raw.len() <= 12 + aead::AES_256_GCM.tag_len() {
        return None;
    }
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&raw[..12]);
    let mut in_out = raw[12..].to_vec();

    let unbound = UnboundKey::new(&aead::AES_256_GCM, key_bytes).ok()?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let plaintext = key
        .open_in_place(nonce, Aad::from(SAVED_LOGIN_AAD), &mut in_out)
        .ok()?;
    serde_json::from_slice::<SavedLogin>(plaintext).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_authenticates_an_account_and_tells_the_old_public_password_apart() {
        let account = |username: &str, password: &str| {
            let (iterations, salt, digest) = hash_password(password).expect("password must hash");
            UserAccount {
                id: 1,
                username: username.into(),
                iterations,
                salt,
                digest,
                is_admin: true,
                created_at: "15/12/2026 08:30".into(),
                updated_at: "15/12/2026 08:30".into(),
            }
        };
        let maria = account("maria", "Clips#Test2026");
        let users = std::slice::from_ref(&maria);

        let session = authenticate_with_users("MARIA", "Clips#Test2026", users).expect("signs in");
        assert_eq!(session.username, "maria");
        assert!(session.is_admin);
        assert!(!session.default_password);
        assert!(authenticate_with_users("maria", "errada", users).is_none());
        assert!(authenticate_with_users("outro", "Clips#Test2026", users).is_none());

        let from_before = account("maria", OLD_PUBLIC_PASSWORD);
        let session = authenticate_with_users("maria", OLD_PUBLIC_PASSWORD, &[from_before])
            .expect("signs in");
        assert!(session.default_password);
    }

    #[test]
    fn hex_round_trip_works() {
        let raw = vec![0x00, 0xab, 0xcd, 0xff];
        let hex = encode_hex(&raw);
        assert_eq!(hex, "00abcdff");
        assert_eq!(decode_hex(&hex).unwrap(), raw);
    }

    #[test]
    fn validates_username_strong_password_and_five_backup_codes() {
        assert_eq!(sanitize_username_input("Alex_123!"), "alex_123");
        assert!(validate_username("abc").is_err()); // < 4
        assert!(validate_username("a_very_long_username_17").is_err()); // > 16
        assert_eq!(validate_username("Alex_99").unwrap(), "alex_99");

        let weak = evaluate_password_strength("abc123");
        assert!(!weak.is_strong());
        assert!(!weak.has_upper);
        assert!(!weak.has_special);
        assert!(validate_strong_password("weakpass1").is_err());

        let strong = evaluate_password_strength("DoClip#2026");
        assert!(strong.is_strong());
        assert!(validate_strong_password("DoClip#2026").is_ok());

        let codes = generate_backup_codes().expect("generate 5 codes");
        assert_eq!(codes.len(), 5);
        let (iters, salt, digest) = hash_backup_code(&codes[0]).expect("hash backup code");
        assert!(verify_backup_code(iters, &salt, &digest, &codes[0]));
        assert!(verify_backup_code(
            iters,
            &salt,
            &digest,
            &codes[0].to_ascii_lowercase().replace('-', "")
        ));
        assert!(!verify_backup_code(iters, &salt, &digest, "WRONG-CODE"));
    }

    #[test]
    fn base32_and_rfc6238_totp_test_vectors_pass() {
        // RFC 4648 & RFC 6238 SHA-1 test secret: ASCII "12345678901234567890"
        let secret = encode_base32(b"12345678901234567890");
        assert_eq!(secret, "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(
            decode_base32(&format_base32_grouped(&secret)).unwrap(),
            b"12345678901234567890"
        );

        // RFC 6238 Appendix B SHA-1 vectors (last 6 digits)
        assert_eq!(totp_code_at(&secret, 59).unwrap(), "287082");
        assert_eq!(totp_code_at(&secret, 1_111_111_109).unwrap(), "081804");
        assert_eq!(totp_code_at(&secret, 1_234_567_890).unwrap(), "005924");

        // Exact step & ±1 step clock skew tolerance
        assert!(verify_totp_code(&secret, "287082", 59));
        assert!(verify_totp_code(&secret, "287 082", 59));
        assert!(verify_totp_code(&secret, "287082", 89)); // +1 step
        assert!(!verify_totp_code(&secret, "287082", 120)); // +2 steps rejected
        assert!(!verify_totp_code(&secret, "000000", 59));

        // Offline setup bundle & QR code SVG
        let setup = build_totp_setup("alex").expect("totp setup must succeed");
        assert!(
            setup
                .otpauth_uri
                .starts_with("otpauth://totp/DoClip:alex?secret=")
        );
        assert!(
            setup
                .otpauth_uri
                .contains("&issuer=DoClip&algorithm=SHA1&digits=6&period=30")
        );
        assert!(setup.qr_width >= 21);
        assert_eq!(setup.qr_modules.len(), setup.qr_width * setup.qr_width);
        assert!(setup.qr_svg.starts_with("<svg "));
    }

    #[test]
    fn repeated_failures_wait_longer_up_to_a_minute_and_never_count_while_waiting() {
        let mut attempts = Attempts::default();
        let mut now = 10_000;
        for failures in 1..=4 {
            attempts = attempts.count(now).expect("no wait yet");
            assert_eq!(attempts.failures, failures);
            assert_eq!(attempts.retry_after, 0);
        }
        for wait in [5, 10, 20, 40, 60, 60] {
            attempts = attempts.count(now).expect("the previous wait is over");
            assert_eq!(attempts.retry_after, now + wait);
            assert_eq!(attempts.count(now), Err(wait), "refused without counting");
            assert_eq!(attempts.count(now + wait - 1), Err(1));
            now += wait;
        }
        // The clock moved back an hour: the wait must not grow with it.
        assert!(attempts.count(now - 3_600).is_ok());
        assert_eq!(wait_after_failures(u32::MAX), MAX_RETRY_WAIT_SECS);
    }

    #[test]
    fn a_totp_code_tells_the_step_it_was_made_for() {
        let secret = encode_base32(b"12345678901234567890");
        assert_eq!(matching_totp_step(&secret, "287082", 59), Some(1));
        assert_eq!(matching_totp_step(&secret, "287082", 89), Some(1));
        assert_eq!(matching_totp_step(&secret, "287082", 120), None);
    }

    #[test]
    fn saved_login_aes_gcm_round_trip_and_tamper_rejection() {
        let key = [0x42u8; 32];
        let sealed = seal_saved_login(&key, "maria", "Str0ng!Pass").expect("seal");
        assert!(!sealed.contains("maria"));
        assert!(!sealed.contains("Str0ng"));

        let opened = open_saved_login(&key, &sealed).expect("open");
        assert_eq!(opened.username, "maria");
        assert_eq!(opened.password, "Str0ng!Pass");
        assert!(!format!("{opened:?}").contains("Str0ng"));

        // Wrong key or tampered blob must fail cleanly
        let wrong_key = [0x99u8; 32];
        assert!(open_saved_login(&wrong_key, &sealed).is_none());
        let mut tampered = sealed.clone();
        let last = tampered.pop().unwrap();
        tampered.push(if last == '0' { '1' } else { '0' });
        assert!(open_saved_login(&key, &tampered).is_none());
    }
}
