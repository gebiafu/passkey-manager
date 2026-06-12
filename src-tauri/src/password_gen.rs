use anyhow::Result;
use rand::Rng;

#[derive(serde::Deserialize)]
pub struct GeneratorOptions {
    pub length: usize,
    pub use_lowercase: bool,
    pub use_uppercase: bool,
    pub use_numbers: bool,
    pub use_symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            length: 16,
            use_lowercase: true,
            use_uppercase: true,
            use_numbers: true,
            use_symbols: true,
            exclude_ambiguous: false,
        }
    }
}

pub fn generate_password(options: &GeneratorOptions) -> Result<String> {
    let mut charset = String::new();

    if options.use_lowercase {
        charset.push_str(if options.exclude_ambiguous { "abcdefghjkmnpqrstuvwxyz" } else { "abcdefghijklmnopqrstuvwxyz" });
    }
    if options.use_uppercase {
        charset.push_str(if options.exclude_ambiguous { "ABCDEFGHJKMNPQRSTUVWXYZ" } else { "ABCDEFGHIJKLMNOPQRSTUVWXYZ" });
    }
    if options.use_numbers {
        charset.push_str(if options.exclude_ambiguous { "23456789" } else { "0123456789" });
    }
    if options.use_symbols {
        charset.push_str("!@#$%^&*()-_=+[]{}|;:,.<>?");
    }

    if charset.is_empty() {
        charset.push_str("abcdefghijklmnopqrstuvwxyz");
    }

    let chars: Vec<char> = charset.chars().collect();
    let mut rng = rand::thread_rng();
    let password: String = (0..options.length)
        .map(|_| chars[rng.gen_range(0..chars.len())])
        .collect();

    Ok(password)
}

pub fn calculate_strength(password: &str) -> u8 {
    let mut score = 0u8;

    if password.len() >= 8 { score += 1; }
    if password.len() >= 12 { score += 1; }
    if password.len() >= 16 { score += 1; }

    if password.chars().any(|c| c.is_lowercase()) { score += 1; }
    if password.chars().any(|c| c.is_uppercase()) { score += 1; }
    if password.chars().any(|c| c.is_numeric()) { score += 1; }
    if password.chars().any(|c| !c.is_alphanumeric()) { score += 1; }

    score.min(5)
}
