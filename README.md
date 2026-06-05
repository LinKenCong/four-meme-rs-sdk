# four_meme_sdk

Production-oriented Rust SDK for integrating with Four.meme REST APIs and BSC contracts.

Use it to build bots, indexers, dashboards, and local-fork test harnesses that need typed Four.meme REST data, quote-first trading plans, event decoding, token creation preparation, and explicit transaction submission boundaries.

## Status

- Pre-1.0 SDK. Public APIs are usable, but minor-version releases may still refine names or response models.
- Source installation from GitHub is the current recommended path until the crate is published to crates.io.
- Requires Rust 1.91 or newer and Alloy 2.x.
- Write helpers can spend real BNB/tokens. Use local forks and explicit operator confirmation before any mainnet transaction.

## Documentation

- [Quickstart](docs/quickstart.md): install, construct a client, read public data, quote trades, prepare token creation, and test writes on a local fork.
- [API Reference](docs/reference/api.md): SDK-facing methods, input/output types, defaults, validation, side effects, and return values.
- [Documentation Style Guide](docs/STYLE.md): documentation structure, safety labels, and writing conventions.
- Compile-checked examples live in [`examples/`](examples/).

## What It Covers

| Area | APIs | Transaction risk |
| --- | --- | --- |
| REST reads | `public_config`, `token_detail`, `token_search`, `token_rankings` | Read-only |
| Token creation | `prepare_create_token`, `prepare_create_token_with_signer`, `submit_create_token`, `submit_prepared_create_token` | Submit methods write |
| Trading | `quote_*`, `plan_*`, `approve_*`, `execute_*` | Approve/execute methods write |
| Events | `recent_events`, `events`, `events_with_chunk_size`, receipt/log parsers | Read-only |
| EIP-8004 | `eip8004_balance`, `build_agent_uri`, `register_agent` | Registration writes |
| Transfers/tax tokens | `send_asset`, `get_tax_token_info` | Transfer writes |

## Safety Model

This SDK can submit irreversible BSC transactions when you call methods prefixed with `submit_`, `execute_`, `approve_`, `send_`, or `register_`. Read methods, quote methods, planning methods, event methods, and methods named `prepare_*` do not broadcast transactions.

- The SDK never reads `.env` files and never stores signer material.
- Pass signer keys explicitly from your own secret manager at the call boundary.
- `prepare_create_token*` does not broadcast, but it signs a Four.meme login challenge, may upload image bytes, calls private Four.meme APIs, resolves `/public/config`, and reads RPC fee data.
- Prefer `SdkConfig::local_fork()` or read-only quote flows while developing.
- Keep mainnet write flows behind explicit operator review of RPC URL, signer, target token, value, approval, calldata, and slippage.
- Do not commit real private keys, access tokens, seed phrases, private RPC URLs, or funded wallet details.

## Installation

### From GitHub

Use the Git dependency until the crate is published to crates.io. For production bots, pin a commit SHA instead of tracking `main`.

```toml
[dependencies]
four_meme_sdk = { git = "https://github.com/LinKenCong/four-meme-rs-sdk", branch = "main" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

Pinned production-style dependency:

```toml
[dependencies]
four_meme_sdk = { git = "https://github.com/LinKenCong/four-meme-rs-sdk", rev = "<commit-sha>" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

If your environment requires SSH access to GitHub, use Cargo's SSH URL form:

```toml
four_meme_sdk = { git = "ssh://git@github.com/LinKenCong/four-meme-rs-sdk.git", rev = "<commit-sha>" }
```

### From A Local Checkout

Use a path dependency when developing this SDK and a downstream application together:

```toml
[dependencies]
four_meme_sdk = { path = "../four-meme-rs-sdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

### From crates.io

After the package is published, install it from crates.io with:

```toml
[dependencies]
four_meme_sdk = "0.2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

## Quick Start

Read platform config without signing or broadcasting:

```rust,no_run
use four_meme_sdk::{FourMemeSdk, SdkConfig};

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(SdkConfig::default())?;
    let config = sdk.public_config().await?;
    println!("raised tokens: {}", config.len());
    Ok(())
}
```

For token search, quote planning, token creation preparation, and local-fork write workflows, read the [Quickstart](docs/quickstart.md).

## Token Creation At A Glance

`CreateTokenRequest` mirrors the official frontend form. Required fields are image, token name, ticker symbol, description, and raised token. Optional fields include website, Twitter, Telegram, `label` (the frontend tag), antisniper, and tax settings.

Important behavior:

- `CreateRaisedToken` is limited to `Bnb`, `Usdt`, and `Usd1`.
- `raisedAmount`, `totalSupply`, `saleRate`, and `symbol` are resolved at runtime from published `/public/config` entries, not hard-coded in the SDK.
- `CreateTokenImage::Url` passes the URL through; `CreateTokenImage::File` uploads bytes before creation preparation.
- `antisniper: None` and `Some(false)` both map to `rushMode: false`; `Some(true)` maps to `rushMode: true`.
- `token_tax_info: None` disables tax and omits `tokenTaxInfo`; `Some(TokenTaxInfo)` enables tax and validates the tax fields.
- Preparation returns `CreateTokenApiOutput { create_arg, signature, creation_fee_wei, calldata }`; submission returns `ConfirmedReceipt`.

See [API Reference: Token Creation](docs/reference/api.md#token-creation) and [`examples/prepare_create.rs`](examples/prepare_create.rs).

## Examples

Compile-checked examples live in `examples/`:

| Example | Purpose |
| --- | --- |
| `public_config.rs` | Read platform raised-token config. |
| `token_search_detail.rs` | Search tokens and fetch detail. |
| `quotes.rs` | Read token state and quote buy/sell paths. |
| `events.rs` | Fetch recent TokenManager2 events. |
| `prepare_create.rs` | Prepare token creation without broadcasting. |
| `eip8004.rs` | Read EIP-8004 balance and register on a local fork when a key is explicitly provided. |

Run examples with normal Cargo commands:

```bash
cargo run --example public_config
cargo check --examples --all-features
```

Read-only examples honor `FOUR_MEME_*` SDK configuration overrides. Examples that need a token address use `FOUR_MEME_EXAMPLE_TOKEN_ADDRESS`. `prepare_create` is additionally gated by `FOUR_MEME_EXAMPLE_ENABLE_PREPARE_CREATE=1` and `FOUR_MEME_EXAMPLE_PRIVATE_KEY` because it calls the Four.meme preparation API, even though it does not broadcast a chain transaction. Transaction examples use `FOUR_MEME_FORK_RPC_URL` and should be run only against a local fork.

## Local Fork E2E Recipe

Docs in this repository avoid broadcasting to mainnet. For application-level end-to-end testing, run against a BSC fork and inject signer material from your secret manager at runtime.

1. Start a BSC fork that preserves chain id `56`.
2. Configure the SDK with `SdkConfig::local_fork().with_rpc_url("http://127.0.0.1:8545")`.
3. Run read paths first: `public_config`, `get_token_info`, `quote_buy`, and `recent_events`.
4. Build plans without broadcasting: `plan_buy`, `plan_sell`, and `prepare_create_token_with_signer`; call `validate_sell_amount` or `align_sell_amount_down` before sell flows that derive amounts from balances.
5. Broadcast only fork transactions after asserting balances, allowances, slippage bounds, expected value, and expected revert handling.
6. Never commit real signer keys, API access tokens, fork snapshots containing secrets, or machine-specific absolute paths.

## TypeScript Script Migration Matrix

| TypeScript script | Rust SDK replacement | Coverage | Notes |
| --- | --- | --- | --- |
| `get-public-config` | `FourMemeSdk::public_config()` | Covered | Returns `PublicConfig` with typed `RaisedToken` entries. |
| `token-list` | `FourMemeSdk::token_search(&TokenSearchRequest)` | Covered | Returns `TokenSearchResponse`; use `token_search_raw` for the full JSON envelope. |
| `token-get` | `FourMemeSdk::token_detail(address)` | Covered | Returns `TokenDetail`; use `token_detail_raw` for the full JSON envelope. |
| `token-rankings` | `FourMemeSdk::token_rankings(&RankingRequest)` | Covered | Returns `TokenRankingResponse`; use `token_rankings_raw` for the full JSON envelope. |
| `quote-buy` | `FourMemeSdk::quote_buy(token, amount, funds)` | Covered | Pass exactly one non-zero input; set the unused value to `U256::ZERO`. |
| `quote-sell` | `FourMemeSdk::quote_sell(token, amount)` | Covered | Uses TokenManagerHelper3 and validates non-zero, GWEI-aligned amount. |
| `execute-buy` | `plan_buy` / `execute_buy` / `execute_buy_with_plan` | Covered | Includes version check, quote lookup, optional ERC-20 approval, and receipt status validation. |
| `execute-sell` | `plan_sell` / `execute_sell` / `execute_sell_with_plan` | Covered | Includes token approval, GWEI-aligned amount validation, sell call selection, and receipt status validation. |
| `send-token` | `FourMemeSdk::send_asset(secret, to, amount, Asset)` | Covered | Supports native BNB and ERC-20 transfers. |
| `create-token-api` | `FourMemeSdk::prepare_create_token_with_signer(signer, CreateTokenRequest)` | Covered | Login, optional image upload, create payload request, signature normalization, and fee estimation; `prepare_create_token(secret, request)` remains a convenience wrapper. |
| `create-token-chain` | `FourMemeSdk::submit_create_token(secret, create_arg, signature, value)` | Covered | Submits reviewed `createToken` calldata; use `parse_created_token_from_receipt` to persist the emitted token address. |
| `create-token-instant` | `prepare_create_token_with_signer` + `submit_prepared_create_token` | Covered | Keeps API preparation and on-chain submission explicit for fee review. |
| `get-token-info` | `FourMemeSdk::get_token_info(token)` | Covered | Typed TokenManagerHelper3 state. |
| `get-tax-token-info` | `FourMemeSdk::get_tax_token_info(token)` | Covered | Typed tax rates, thresholds, quote token, and founder address. |
| `get-recent-events` | `FourMemeSdk::recent_events(block_count)` | Covered | Fetches decoded TokenManager2 logs. |
| `verify-events` | `FourMemeSdk::events(from_block, to_block)` | Partial | Retrieval and decoding are covered; business assertions stay caller-owned. |
| `8004-balance` | `FourMemeSdk::eip8004_balance(owner)` | Covered | Reads EIP-8004 NFT balance. |
| `8004-register` | `FourMemeSdk::register_agent(secret, name, image_url, description)` | Covered | Validates metadata, broadcasts registration, checks receipt, and decodes `agent_id`. |

## Quality Gate

Repository quality gate:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo check --examples --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
rg -n "(PRIVATE_KEY|meme-web-access|0x[a-fA-F0-9]{64})" .
```

The final `rg` command should report only placeholders, protocol/header names, test fixtures, or documentation warnings.

## Module Map

- `api`: REST reads and token creation preparation.
- `client`: SDK construction, HTTP client options, retry policy, and provider setup.
- `config`: profiles, defaults, environment parsing, and address overrides.
- `contracts`: generated Alloy bindings for supported contracts; low-level escape hatch.
- `trade`: token info, quotes, plans, writes, transfers, and tax-token reads.
- `events`: TokenManager2 log queries and decoding.
- `eip8004`: agent NFT reads, registration, and URI construction.
- `types`: request/response models shared across modules.
- `utils`: parsing and normalization helpers.
- `wallet`: signer creation and signer-address assertions.

## License

MIT

## Origin

This Rust SDK migrates and hardens the functionality originally provided by the [`@four-meme/four-meme-ai`](https://www.npmjs.com/package/@four-meme/four-meme-ai) package into a Rust-native API. The goal is to keep the same Four.meme integration coverage while adding typed models, explicit transaction planning, receipt validation, local-fork oriented examples, and Rust release/CI quality gates.
