//! TokenManager2 event query helpers for monitoring and deterministic backfills.

use alloy::primitives::{B256, Log as PrimitiveLog};
use alloy::providers::Provider;
use alloy::rpc::types::{
    TransactionReceipt,
    eth::{Filter, Log},
};
use alloy::sol_types::SolEvent;

use crate::client::FourMemeSdk;
use crate::contracts::TokenManager2;
use crate::error::{Result, SdkError};
use crate::types::{
    CreatedToken, EventBlockRange, LiquidityAddedEvent, RawTokenManagerEvent, TokenCreateEvent,
    TokenEvent, TokenEventMetadata, TokenManagerEvent, TokenPurchaseEvent, TokenSaleEvent,
};

const DEFAULT_EVENT_BLOCK_CHUNK_SIZE: u64 = 2_000;

/// Parses the `TokenCreate` event from a TokenManager2 `createToken` transaction receipt.
pub fn parse_created_token_from_receipt(receipt: &TransactionReceipt) -> Result<CreatedToken> {
    receipt
        .inner
        .logs()
        .iter()
        .find_map(|log| {
            parse_created_token_from_primitive_log(
                &log.inner,
                log.transaction_hash,
                log.block_number,
            )
        })
        .ok_or_else(|| SdkError::validation("receipt", "missing TokenCreate event"))
}

/// Parses a `TokenCreate` event from one log, preserving metadata when it is available.
pub fn parse_created_token_from_log(log: &Log) -> Option<CreatedToken> {
    parse_created_token_from_primitive_log(&log.inner, log.transaction_hash, log.block_number)
}

fn parse_created_token_from_primitive_log(
    log: &PrimitiveLog,
    transaction_hash: Option<B256>,
    block_number: Option<u64>,
) -> Option<CreatedToken> {
    if log.topics().first().copied() != Some(TokenManager2::TokenCreate::SIGNATURE_HASH) {
        return None;
    }

    let decoded = TokenManager2::TokenCreate::decode_log(log).ok()?;
    Some(created_token_from_event(
        TokenCreateEvent::from(decoded.data),
        transaction_hash,
        block_number,
    ))
}

impl FourMemeSdk {
    /// Fetches TokenManager2 events from the most recent `block_count` blocks.
    pub async fn recent_events(&self, block_count: u64) -> Result<Vec<TokenEvent>> {
        let latest = self
            .provider
            .get_block_number()
            .await
            .map_err(|error| SdkError::Contract(error.to_string()))?;
        let from = latest.saturating_sub(block_count);
        self.events(from, Some(latest)).await
    }

    /// Fetches TokenManager2 events over a deterministic block range.
    pub async fn events(&self, from_block: u64, to_block: Option<u64>) -> Result<Vec<TokenEvent>> {
        self.events_with_chunk_size(from_block, to_block, DEFAULT_EVENT_BLOCK_CHUNK_SIZE)
            .await
    }

    /// Fetches events with an explicit maximum block range per provider request.
    pub async fn events_with_chunk_size(
        &self,
        from_block: u64,
        to_block: Option<u64>,
        chunk_size: u64,
    ) -> Result<Vec<TokenEvent>> {
        let to_block = match to_block {
            Some(to_block) => to_block,
            None => self
                .provider
                .get_block_number()
                .await
                .map_err(|error| SdkError::Contract(error.to_string()))?,
        };
        let ranges = EventBlockRange::chunked(from_block, to_block, chunk_size)?;
        let mut events = Vec::new();

        for range in ranges {
            let filter = self.token_manager_event_filter(range.from_block, range.to_block);
            let logs = self
                .provider
                .get_logs(&filter)
                .await
                .map_err(|error| SdkError::Contract(error.to_string()))?;
            events.extend(logs.into_iter().map(decode_token_manager_event));
        }

        Ok(events)
    }

    fn token_manager_event_filter(&self, from_block: u64, to_block: u64) -> Filter {
        Filter::new()
            .address(self.config.addresses.token_manager2)
            .from_block(from_block)
            .to_block(to_block)
            .event_signature(TokenManagerEvent::signature_hashes())
    }
}

fn created_token_from_event(
    event: TokenCreateEvent,
    transaction_hash: Option<B256>,
    block_number: Option<u64>,
) -> CreatedToken {
    CreatedToken {
        creator: event.creator,
        token: event.token,
        request_id: event.request_id,
        name: event.name,
        symbol: event.symbol,
        total_supply: event.total_supply,
        launch_time: event.launch_time,
        launch_fee: event.launch_fee,
        transaction_hash,
        block_number,
    }
}

fn decode_token_manager_event(log: Log) -> TokenEvent {
    let metadata = TokenEventMetadata::from_log(&log);
    let kind = match log.topic0().copied() {
        Some(TokenManager2::TokenCreate::SIGNATURE_HASH) => {
            decode_known_event::<TokenManager2::TokenCreate, _>(&log, TokenCreateEvent::from)
        }
        Some(TokenManager2::TokenPurchase::SIGNATURE_HASH) => {
            decode_known_event::<TokenManager2::TokenPurchase, _>(&log, TokenPurchaseEvent::from)
        }
        Some(TokenManager2::TokenSale::SIGNATURE_HASH) => {
            decode_known_event::<TokenManager2::TokenSale, _>(&log, TokenSaleEvent::from)
        }
        Some(TokenManager2::LiquidityAdded::SIGNATURE_HASH) => {
            decode_known_event::<TokenManager2::LiquidityAdded, _>(&log, LiquidityAddedEvent::from)
        }
        topic0 => TokenManagerEvent::Raw(RawTokenManagerEvent::from_log(&log, topic0)),
    };

    TokenEvent { metadata, kind }
}

fn decode_known_event<TEvent, TTyped>(
    log: &Log,
    build_typed: impl FnOnce(TEvent) -> TTyped,
) -> TokenManagerEvent
where
    TEvent: SolEvent,
    TTyped: Into<TokenManagerEvent>,
{
    match log.log_decode::<TEvent>() {
        Ok(decoded) => build_typed(decoded.inner.data).into(),
        Err(_) => {
            TokenManagerEvent::Raw(RawTokenManagerEvent::from_log(log, log.topic0().copied()))
        }
    }
}
