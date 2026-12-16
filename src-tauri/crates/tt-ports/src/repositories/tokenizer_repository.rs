use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use tt_domain::errors::DomainError;

/// Estimates, and whether the fallback tokenizer made them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estimated<T> {
    pub value: T,
    /// The model's own tokenizer could not be downloaded, so the fallback tokenizer estimated in
    /// its place. Estimates for the model may differ once it downloads.
    pub fallback: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenPrefixMode {
    PlainText,
    MessageContent,
}

/// Tokenizers by model name. Counts are estimates; `encode` and `decode` are exact.
///
/// The other methods use the tokenizer that `ensure_model_ready` prepared for the name.
#[async_trait]
pub trait TokenizerRepository: Send + Sync {
    /// Prepares the tokenizer of the model the name resolves to. A name no tokenizer is known for
    /// uses the o200k tokenizer.
    async fn ensure_model_ready(&self, model: &str) -> Result<(), DomainError>;

    fn encode(&self, model: &str, text: &str) -> Result<Vec<u32>, DomainError>;

    fn decode(&self, model: &str, token_ids: &[u32]) -> Result<String, DomainError>;

    /// Estimates each request, a list of OpenAI-style messages, with the tokens that frame each
    /// message and the reply.
    fn estimate_messages(
        &self,
        model: &str,
        requests: &[&[Value]],
    ) -> Result<Estimated<Vec<usize>>, DomainError>;

    /// Estimates plain text, without message framing.
    fn estimate_text(&self, model: &str, text: &str) -> Result<Estimated<usize>, DomainError>;

    /// Count `i` estimates `base` plus `suffixes[..=i]` concatenated in order.
    /// [`TokenPrefixMode::MessageContent`] adds framing for a content-only message.
    /// Empty text is zero. After the first count at or above `stop_at`, the remaining entries
    /// repeat that count.
    fn estimate_prefixes(
        &self,
        model: &str,
        mode: TokenPrefixMode,
        base: &str,
        suffixes: &[String],
        stop_at: Option<usize>,
    ) -> Result<Estimated<Vec<usize>>, DomainError>;
}
