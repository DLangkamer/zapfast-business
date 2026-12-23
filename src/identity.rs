//! Keep these stable across Business upgrades. Never reuse upstream identities.
pub const NAME: &str = "ZapFast Business";
pub const SLUG: &str = "zapfast-business";
pub const APPLICATION_ID: &str = "io.github.DLangkamer.ZapFastBusiness";
pub const KEYRING_SERVICE: &str = "io.github.DLangkamer.ZapFastBusiness.archive";

/// `text` with the original product's name replaced by this one's, for
/// translated messages shared with upstream.
pub fn rename(text: &str) -> String {
    text.replace("ZapFast", NAME)
}
