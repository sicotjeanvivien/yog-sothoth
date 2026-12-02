use super::make_metadata::make_metadata;
use super::pk::pk;

/// `item` on a MET/SOL pool, both sides resolved.
pub(crate) fn on_met_sol<I>(item: I) -> crate::application::Paired<I> {
    let side = |seed, symbol| crate::application::EnrichedToken {
        mint: Some(pk(seed)),
        metadata: Some(make_metadata(pk(seed), symbol)),
    };
    crate::application::Paired {
        item,
        token_a: side(200, "MET"),
        token_b: side(201, "SOL"),
    }
}

/// The pair of [`on_met_sol`], as an item embeds it.
pub(crate) fn met_sol_wire() -> serde_json::Value {
    let side = |seed, symbol: &str| {
        serde_json::json!({
            "mint": pk(seed).to_string(), "symbol": symbol, "name": format!("{symbol} token"),
            "decimals": 9, "logoUri": null
        })
    };
    serde_json::json!({"tokenA": side(200, "MET"), "tokenB": side(201, "SOL")})
}

impl<I> crate::application::Paired<I> {
    /// The item with two unresolved sides, as a test builds a response from an event.
    pub(crate) fn unpaired(item: I) -> Self {
        Self {
            item,
            token_a: crate::application::EnrichedToken::unresolved(),
            token_b: crate::application::EnrichedToken::unresolved(),
        }
    }
}
