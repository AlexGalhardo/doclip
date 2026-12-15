use std::num::NonZeroU32;

use ring::pbkdf2;
use ring::rand::{SecureRandom as _, SystemRandom};

use crate::domain::{AuthSession, UserAccount};

pub const DEFAULT_USERNAME: &str = "alex";
pub const DEFAULT_PASSWORD: &str = "alex123";
pub const USER_PASSWORD_ITERATIONS: u32 = 100_000;
pub const USERNAME_MIN_LEN: usize = 3;
pub const USERNAME_MAX_LEN: usize = 32;
pub const PASSWORD_MIN_LEN: usize = 6;
pub const PASSWORD_MAX_LEN: usize = 64;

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
}
