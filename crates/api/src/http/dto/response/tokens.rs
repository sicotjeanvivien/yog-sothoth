mod embedded_token_response;
mod item;
mod price;

pub(super) use embedded_token_response::EmbeddedTokenResponse;
pub(crate) use item::TokenResponse;
pub(crate) use price::TokenPriceResponse;

/// Only an `http`/`https` URL is kept: under another scheme `url` accepts what
/// the web's `z.url()` refuses, and a browser shows neither `ipfs:` nor `blob:`.
fn logo_uri(raw: Option<String>) -> Option<String> {
    // ⚠️ No `trim()`: Rust's strips U+0085, JS's keeps it, so a trimmed
    // value would pass here and fail on the web.
    raw.filter(|s| url::Url::parse(s).is_ok_and(|u| matches!(u.scheme(), "http" | "https")))
}

#[cfg(test)]
#[path = "tests/tokens_tests.rs"]
mod tests;
