# Quickstart

This guide shows the shortest safe path from installation to read-only calls, quote planning, token creation preparation, and local-fork write testing.

## Install

Use the Git dependency until the crate is published to crates.io. Pin a commit SHA for production bots.

```toml
[dependencies]
four_meme_sdk = { git = "https://github.com/LinKenCong/four-meme-rs-sdk", branch = "main" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

Pinned dependency:

```toml
[dependencies]
four_meme_sdk = { git = "https://github.com/LinKenCong/four-meme-rs-sdk", rev = "<commit-sha>" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

Local SDK development:

```toml
[dependencies]
four_meme_sdk = { path = "../four-meme-rs-sdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

Future crates.io form after publication:

```toml
[dependencies]
four_meme_sdk = "0.2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
alloy = { version = "2", features = ["primitives"] }
```

## Construct A Client

`SdkConfig::default()` is the same as `SdkConfig::mainnet()`. It targets BSC chain id `56`, Four.meme's public API base, the default public BSC RPC URL, and the known Four.meme contract addresses.

```rust,no_run
use four_meme_sdk::{FourMemeSdk, SdkConfig};

fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(SdkConfig::default())?;
    assert_eq!(sdk.config().chain_id, four_meme_sdk::config::BSC_CHAIN_ID);
    Ok(())
}
```

Use `FourMemeSdk::local_fork()` or `SdkConfig::local_fork()` for write-flow development. It keeps BSC chain id `56` and mainnet contract addresses, but points RPC calls to `http://127.0.0.1:8545`.

```rust,no_run
use four_meme_sdk::{FourMemeSdk, SdkConfig};

fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(
        SdkConfig::local_fork().with_rpc_url("http://127.0.0.1:8545"),
    )?;
    assert_eq!(sdk.config().chain_id, 56);
    Ok(())
}
```

The SDK does not load `.env` files. If your application wants environment-based configuration, load the environment first and then call `SdkConfig::from_env()` or `FourMemeSdk::from_env()`.

Supported optional variables:

| Variable | Purpose |
| --- | --- |
| `FOUR_MEME_PROFILE` | `mainnet` or `local-fork`; defaults to `mainnet`. |
| `FOUR_MEME_API_BASE` | Override the Four.meme REST API base URL. |
| `FOUR_MEME_RPC_URL` | Override the HTTP RPC endpoint. |
| `FOUR_MEME_CHAIN_ID` | Override the chain id; currently only `56` is accepted. |
| `FOUR_MEME_TOKEN_MANAGER2` | Override the TokenManager2 contract address. |
| `FOUR_MEME_TOKEN_MANAGER_HELPER3` | Override the TokenManagerHelper3 contract address. |
| `FOUR_MEME_EIP8004_NFT` | Override the EIP-8004 NFT contract address. |

## Read Public Config

This is a REST read. It does not require a signer and does not broadcast a transaction.

```rust,no_run
use four_meme_sdk::{FourMemeSdk, SdkConfig};

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(SdkConfig::default())?;
    let config = sdk.public_config().await?;

    for token in config.raised_tokens() {
        println!("{} {:?}", token.symbol, token.status);
    }

    Ok(())
}
```

## Search And Fetch Tokens

`TokenSearchRequest::default()` uses Four.meme's common published-token defaults: `type=HOT`, `list_type=NOR`, `page_index=1`, `page_size=30`, `status=PUBLISH`, and `sort=DESC`.

```rust,no_run
use four_meme_sdk::{FourMemeSdk, SdkConfig, TokenSearchRequest};
use four_meme_sdk::utils::parse_address;

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(SdkConfig::default())?;

    let search = sdk.token_search(&TokenSearchRequest::default()).await?;
    println!("token count on page: {}", search.list.len());

    let token = parse_address("0x0000000000000000000000000000000000000001")?;
    let detail = sdk.token_detail(token).await?;
    println!("token symbol: {:?}", detail.symbol);

    Ok(())
}
```

Use `token_detail_raw`, `token_search_raw`, and `token_rankings_raw` when you need the complete upstream JSON envelope instead of the typed compatibility model.

## Quote Before Trading

Quotes and plans are RPC reads. They do not broadcast transactions. Use them to calculate approvals, calldata, transaction value, and slippage limits before any write.

```rust,no_run
use alloy::primitives::U256;
use four_meme_sdk::{BuyMode, FourMemeSdk, SdkConfig};
use four_meme_sdk::utils::parse_address;

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    let sdk = FourMemeSdk::new(SdkConfig::default())?;
    let token = parse_address("0x0000000000000000000000000000000000000001")?;

    let mode = BuyMode::FixedFunds {
        funds: U256::from(1_000_000_000_000_000_u64),
        min_amount: U256::from(1_u64),
    };
    let plan = sdk.plan_buy(token, mode).await?;

    println!("token manager: {}", plan.token_manager);
    println!("approval required: {}", plan.approval.is_some());
    println!("transaction value: {}", plan.execution.value());

    Ok(())
}
```

For sells, raw token amounts must be non-zero and aligned to `SELL_AMOUNT_GWEI_GRANULARITY` (`1_000_000_000`) raw token units. Use `align_sell_amount_down`, `is_sell_amount_aligned`, or `validate_sell_amount` before sell planning.

## Prepare Token Creation Without Broadcasting

Token creation preparation is not a chain write, but it is not purely read-only. It signs a Four.meme login challenge, may upload image bytes, calls private Four.meme APIs, resolves the selected raised token from `/public/config`, and reads on-chain fee data.

```rust,no_run
use four_meme_sdk::{
    signer_from_private_key, CreateRaisedToken, CreateTokenImage, CreateTokenRequest,
    FourMemeSdk, SdkConfig, TokenLabel,
};

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    let signer_key = std::env::var("FOUR_MEME_SIGNER_KEY")
        .expect("load signer key from your secret manager");
    let signer = signer_from_private_key(&signer_key)?;
    let sdk = FourMemeSdk::new(SdkConfig::default())?;

    let prepared = sdk
        .prepare_create_token_with_signer(
            &signer,
            CreateTokenRequest {
                image: CreateTokenImage::Url("https://example.invalid/token.png".to_string()),
                name: "Example Token".to_string(),
                ticker_symbol: "EXAMPLE".to_string(),
                description: "Prepared by a caller-owned signer.".to_string(),
                raised_token: CreateRaisedToken::Bnb,
                website: None,
                twitter: None,
                telegram: None,
                label: Some(TokenLabel::Meme),
                antisniper: None,
                token_tax_info: None,
            },
        )
        .await?;

    println!("creation fee wei: {}", prepared.creation_fee_wei);
    println!("calldata: {}", prepared.calldata);

    Ok(())
}
```

Creation request notes:

- Required fields: `image`, `name`, `ticker_symbol`, `description`, and `raised_token`.
- `raised_token` is limited to `CreateRaisedToken::Bnb`, `CreateRaisedToken::Usdt`, and `CreateRaisedToken::Usd1`.
- The SDK resolves `raisedAmount`, `totalSupply`, `saleRate`, and `symbol` from the selected published `/public/config` entry at runtime.
- `CreateTokenImage::Url` passes the URL through; `CreateTokenImage::File` uploads file bytes first.
- `antisniper: None` and `Some(false)` both map to `rushMode: false`; `Some(true)` maps to `rushMode: true`.
- `token_tax_info: None` disables tax. `Some(TokenTaxInfo)` enables tax and sends `tokenTaxInfo`.

See `examples/prepare_create.rs` for a compile-checked version gated by explicit environment variables.

## Local-Fork Write Flow

Write methods can spend real BNB or tokens on mainnet. Use a local BSC fork first.

1. Start a BSC fork that preserves chain id `56`.
2. Configure `SdkConfig::local_fork().with_rpc_url("http://127.0.0.1:8545")`.
3. Run read paths first: `public_config`, `get_token_info`, `quote_buy`, and `recent_events`.
4. Build plans without broadcasting: `plan_buy`, `plan_sell`, and `prepare_create_token_with_signer`.
5. Review signer, target token, calldata, `msg.value`, approvals, slippage, and balances.
6. Broadcast only on the fork using methods such as `submit_prepared_create_token`, `execute_buy_plan`, `execute_sell_plan`, `send_asset`, or `register_agent`.

## Examples

Compile-checked examples live in `examples/`:

| Example | Purpose |
| --- | --- |
| `public_config.rs` | Read platform raised-token config. |
| `token_search_detail.rs` | Search tokens and fetch token detail. |
| `quotes.rs` | Read token state and quote buy/sell paths. |
| `events.rs` | Fetch recent TokenManager2 events. |
| `prepare_create.rs` | Prepare token creation without broadcasting. |
| `eip8004.rs` | Read EIP-8004 balance and register on a local fork when opted in. |

Run examples with Cargo:

```bash
cargo run --example public_config
cargo check --examples --all-features
```

Read-only examples honor `FOUR_MEME_*` SDK configuration overrides. Examples that need a token address use `FOUR_MEME_EXAMPLE_TOKEN_ADDRESS`. `prepare_create` additionally requires `FOUR_MEME_EXAMPLE_ENABLE_PREPARE_CREATE=1` and `FOUR_MEME_EXAMPLE_PRIVATE_KEY`. Transaction examples should run only against a local fork using `FOUR_MEME_FORK_RPC_URL`.

## Next Steps

- Read the full API reference: `docs/reference/api.md`.
- Review the documentation style guide: `docs/STYLE.md`.
- Inspect compile-checked examples under `examples/` before writing production bots.
