use std::num::NonZeroU32;

use ring::pbkdf2;
use ring::rand::{SecureRandom as _, SystemRandom};

use crate::domain::{AuthSession, UserAccount};

pub const DEFAULT_USERNAME: &str = "alex";
pub const DEFAULT_PASSWORD: &str = "alex123";
pub const USER_PASSWORD_ITERATIONS: u32 = 100_000;
pub const USERNAME_MIN_LEN: usize = 4;
pub const USERNAME_MAX_LEN: usize = 16;
pub const PASSWORD_MIN_LEN: usize = 6;
pub const STRONG_PASSWORD_MIN_LEN: usize = 8;
pub const PASSWORD_MAX_LEN: usize = 64;
pub const BACKUP_CODE_COUNT: usize = 5;

const BACKUP_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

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
    let iterations =
        NonZeroU32::new(USER_PASSWORD_ITERATIONS).ok_or("Invalid PBKDF2 iterations")?;
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        &salt,
        normalized.as_bytes(),
        &mut digest,
    );
    Ok((USER_PASSWORD_ITERATIONS, salt.to_vec(), digest.to_vec()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_authenticates_default_alex_account() {
        let (iterations, salt, digest) =
            hash_password(DEFAULT_PASSWORD).expect("default password must hash");
        let alex = UserAccount {
            id: 1,
            username: DEFAULT_USERNAME.into(),
            iterations,
            salt,
            digest,
            is_admin: true,
            created_at: "15/12/2026 08:30".into(),
            updated_at: "15/12/2026 08:30".into(),
        };

        let session = authenticate_with_users("alex", "alex123", std::slice::from_ref(&alex))
            .expect("alex / alex123 must authenticate");
        assert_eq!(session.username, "alex");
        assert!(session.is_admin);

        assert!(authenticate_with_users("ALEX", "alex123", std::slice::from_ref(&alex)).is_some());
        assert!(authenticate_with_users("alex", "errada", std::slice::from_ref(&alex)).is_none());
        assert!(authenticate_with_users("outro", "alex123", &[alex]).is_none());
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
}
