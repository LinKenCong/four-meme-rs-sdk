# API Reference

This reference documents the SDK-facing public API for `four_meme_sdk`.

Generated Alloy contract bindings are publicly reachable through `four_meme_sdk::contracts`, but they are treated as a low-level escape hatch. Prefer the high-level APIs documented here unless you intentionally need raw ABI bindings.

## Safety Labels

| Label | Meaning |
| --- | --- |
| Pure helper | No network, no signer, no transaction. |
| No network | Constructs SDK state or validates input without network calls. |
| REST read | Calls a Four.meme read endpoint. |
| External API side effect | Signs an API login challenge, uploads files, or calls private Four.meme APIs without broadcasting a chain transaction. |
| RPC read | Calls a BSC RPC endpoint or contract view. |
| Chain write | Broadcasts a BSC transaction and validates the receipt status. |

`prepare_*`, quote, planning, read, and event methods do not broadcast transactions. `submit_*`, `execute_*`, `approve_*`, `send_*`, and `register_*` methods can broadcast irreversible BSC transactions.

## Result And Error Types

```rust
pub type Result<T> = std::result::Result<T, SdkError>;
```

| Type | Purpose |
| --- | --- |
| `SdkError` | Stable SDK error enum for validation, config, HTTP, REST business, RPC/provider, transaction, signing, serialization, IO, and parsing failures. |
| `RedactedContext` | Error context container that redacts secret-looking values. |
| `RedactedContextEntry` | One redacted context key/value pair. |

Important constructors and helpers:

```rust
SdkError::validation(field, message)
SdkError::config(field, message)
SdkError::http(operation, error)
SdkError::rest_business(code, message, context)
SdkError::rpc_provider(operation, error)
SdkError::transaction_failed(operation, error)
SdkError::transaction_failed_with_hash(operation, tx_hash, error)
SdkError::signing(operation, error)
SdkError::serialization(operation, error)
SdkError::io(operation, error)
RedactedContext::new(entries)
RedactedContext::empty()
RedactedContext::entries()
RedactedContextEntry::key()
RedactedContextEntry::value()
```

## Client Construction

### `FourMemeSdk`

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `new` | `pub fn new(config: SdkConfig) -> Result<Self>` | No network | Validated SDK client. |
| `builder` | `pub fn builder() -> FourMemeSdkBuilder` | No network | Builder with mainnet defaults. |
| `mainnet` | `pub fn mainnet() -> Result<Self>` | No network | SDK using `SdkConfig::mainnet()`. |
| `local_fork` | `pub fn local_fork() -> Result<Self>` | No network | SDK using `SdkConfig::local_fork()`. |
| `from_env` | `pub fn from_env() -> Result<Self>` | No network | SDK from `FOUR_MEME_*` environment overrides. |
| `from_profile` | `pub fn from_profile(profile: ConfigProfile) -> Result<Self>` | No network | SDK from a built-in profile. |
| `config` | `pub fn config(&self) -> &SdkConfig` | Pure helper | Borrowed runtime config. |
| `signer_provider` | `pub fn signer_provider(&self, signer: PrivateKeySigner) -> Result<DynProvider<Ethereum>>` | No network | Signer-backed Alloy provider for the configured RPC URL. |

Validation:

- Chain id must be `56`.
- API and RPC URLs must be `http` or `https` and include a host.
- Contract addresses must be non-zero.
- Builder HTTP timeout and connect timeout must be greater than zero.
- Builder user agent must not be empty.

### `FourMemeSdkBuilder`

| API | Signature | Default / Behavior |
| --- | --- | --- |
| `new` | `pub fn new() -> Self` | Uses mainnet config, 30 second timeout, 10 second connect timeout, default user agent, and idempotent retries. |
| `config` | `pub fn config(self, config: SdkConfig) -> Self` | Replaces full SDK config. |
| `api_base` | `pub fn api_base(self, api_base: impl Into<String>) -> Self` | Overrides REST API base URL. |
| `rpc_url` | `pub fn rpc_url(self, rpc_url: impl Into<String>) -> Self` | Overrides RPC URL. |
| `chain_id` | `pub fn chain_id(self, chain_id: u64) -> Self` | Overrides chain id; only `56` validates. |
| `timeout` | `pub fn timeout(self, timeout: Duration) -> Self` | Sets request timeout. |
| `connect_timeout` | `pub fn connect_timeout(self, connect_timeout: Duration) -> Self` | Sets connect timeout. |
| `user_agent` | `pub fn user_agent(self, user_agent: impl Into<String>) -> Self` | Sets HTTP user agent. |
| `reqwest_client` | `pub fn reqwest_client(self, http: reqwest::Client) -> Self` | Supplies caller-owned HTTP client. |
| `retry_policy` | `pub fn retry_policy(self, retry_policy: RetryPolicy) -> Self` | Overrides retry policy. |
| `idempotent_retries` | `pub fn idempotent_retries(self, max_retries: u8) -> Self` | Retries idempotent HTTP methods. |
| `build` | `pub fn build(self) -> Result<FourMemeSdk>` | Validates config and HTTP options, then constructs the client. |

### `RetryPolicy`

| API | Signature | Behavior |
| --- | --- | --- |
| `disabled` | `pub fn disabled() -> Self` | Disables retries. |
| `idempotent` | `pub fn idempotent(max_retries: u8) -> Self` | Retries idempotent HTTP methods on timeout/connect errors, HTTP 429, and 5xx statuses. |

## Configuration

### Types And Constants

| Item | Purpose |
| --- | --- |
| `ConfigProfile::Mainnet` | BSC mainnet profile. |
| `ConfigProfile::LocalFork` | Local BSC mainnet fork profile. |
| `Addresses` | Contract addresses: `token_manager2`, `token_manager_helper3`, `eip8004_nft`. |
| `SdkConfig` | Runtime REST/RPC/contract configuration. |
| `BSC_CHAIN_ID` | `56`. |
| `DEFAULT_API_BASE` | Default Four.meme REST base URL. |
| `DEFAULT_BSC_RPC_URL` | Default public BSC RPC URL. |
| `LOCAL_FORK_RPC_URL` | `http://127.0.0.1:8545`. |
| `DEFAULT_HTTP_TIMEOUT` | 30 seconds. |
| `DEFAULT_CONNECT_TIMEOUT` | 10 seconds. |
| `DEFAULT_IDEMPOTENT_RETRIES` | 2. |
| `DEFAULT_USER_AGENT` | `four_meme_sdk/<crate-version>`. |

`ConfigProfile` parsing accepts `mainnet`, `local-fork`, `local_fork`, and `localfork`.

### `SdkConfig`

| API | Signature | Behavior |
| --- | --- | --- |
| `new` | `pub fn new() -> Self` | Same as `default()` and `mainnet()`. |
| `mainnet` | `pub fn mainnet() -> Self` | Default API, RPC, BSC chain id, and mainnet addresses. |
| `local_fork` | `pub fn local_fork() -> Self` | Same chain id and addresses, local RPC URL. |
| `from_profile` | `pub fn from_profile(profile: ConfigProfile) -> Self` | Selects built-in profile. |
| `from_env` | `pub fn from_env() -> Result<Self>` | Reads optional `FOUR_MEME_*` overrides and validates. |
| `with_api_base` | `pub fn with_api_base(self, api_base: impl Into<String>) -> Self` | Overrides API base. |
| `with_rpc_url` | `pub fn with_rpc_url(self, rpc_url: impl Into<String>) -> Self` | Overrides RPC URL. |
| `with_chain_id` | `pub fn with_chain_id(self, chain_id: u64) -> Self` | Overrides chain id. |
| `with_addresses` | `pub fn with_addresses(self, addresses: Addresses) -> Self` | Overrides contract addresses. |
| `validate` | `pub fn validate(&self) -> Result<()>` | Validates chain id, URLs, and addresses. |

Environment variables:

| Variable | Purpose |
| --- | --- |
| `FOUR_MEME_PROFILE` | `mainnet` or `local-fork`; defaults to `mainnet`. |
| `FOUR_MEME_API_BASE` | Override REST API base. |
| `FOUR_MEME_RPC_URL` | Override RPC URL. |
| `FOUR_MEME_CHAIN_ID` | Override chain id; only `56` validates. |
| `FOUR_MEME_TOKEN_MANAGER2` | Override TokenManager2 address. |
| `FOUR_MEME_TOKEN_MANAGER_HELPER3` | Override TokenManagerHelper3 address. |
| `FOUR_MEME_EIP8004_NFT` | Override EIP-8004 NFT address. |

The SDK does not load `.env` files automatically.

### `Addresses`

| API | Signature | Behavior |
| --- | --- | --- |
| `mainnet` | `pub fn mainnet() -> Self` | Known Four.meme mainnet contract addresses. |
| `local_fork` | `pub fn local_fork() -> Self` | Same addresses as mainnet. |
| `validate` | `pub fn validate(&self) -> Result<()>` | Rejects zero addresses. |

## REST Reads

All methods in this section decode Four.meme response envelopes into typed models unless the method name ends with `_raw`.

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `public_config` | `pub async fn public_config(&self) -> Result<PublicConfig>` | REST read: `GET /public/config` | Raised-token config and compatibility fields. |
| `token_detail` | `pub async fn token_detail(&self, address: Address) -> Result<TokenDetail>` | REST read | Typed token detail. |
| `token_detail_raw` | `pub async fn token_detail_raw(&self, address: Address) -> Result<Value>` | REST read | Complete upstream JSON envelope. |
| `token_search` | `pub async fn token_search(&self, request: &TokenSearchRequest) -> Result<TokenSearchResponse>` | REST read via POST | Typed token list. |
| `token_search_raw` | `pub async fn token_search_raw(&self, request: &TokenSearchRequest) -> Result<Value>` | REST read via POST | Complete upstream JSON envelope. |
| `token_rankings` | `pub async fn token_rankings(&self, request: &RankingRequest) -> Result<TokenRankingResponse>` | REST read via POST | Typed ranking list. |
| `token_rankings_raw` | `pub async fn token_rankings_raw(&self, request: &RankingRequest) -> Result<Value>` | REST read via POST | Complete upstream JSON envelope. |

### REST Request Types

`TokenSearchRequest`:

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `type` | `String` | `HOT` | Four.meme search type. |
| `list_type` | `String` | `NOR` | List type. |
| `page_index` | `u32` | `1` | Page index. |
| `page_size` | `u32` | `30` | Page size. |
| `status` | `String` | `PUBLISH` | Token status filter. |
| `sort` | `String` | `DESC` | Sort direction. |
| `keyword` | `Option<String>` | `None` | Optional keyword. |
| `symbol` | `Option<String>` | `None` | Optional raised-token or symbol filter. |
| `tag` | `Option<Vec<String>>` | `None` | Optional search tag filter. |
| `version` | `Option<String>` | `None` | Optional token version filter. |

`RankingRequest::new(ranking_type)` creates:

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `type` | `String` | caller input | Ranking type sent to Four.meme. |
| `page_size` | `u32` | `20` | Ranking page size. |
| `symbol`, `version`, `ranking_kind` | `Option<String>` | `None` | Optional filters. |
| `min_cap`, `max_cap`, `min_vol`, `max_vol`, `min_hold`, `max_hold` | `Option<f64>` | `None` | Optional numeric filters. |

### REST Response Types

| Type | Important Fields |
| --- | --- |
| `PublicConfig` | `raised_tokens: Vec<RaisedToken>`, `extra: CompatibilityFields`; methods `len`, `is_empty`, `raised_tokens`. |
| `RaisedToken` | `symbol`, `symbol_address`, `total_amount`, `total_b_amount`, `sale_rate`, `status`, `extra`. |
| `TokenDetail` | Token address/name/symbol/image/status/metrics plus `raised_token` and `extra`. Numeric-looking REST fields are often stored as `Option<String>`. |
| `TokenSummary` | Search/ranking summary fields and `extra`. |
| `TokenListResponse<T>` | `list`, `total`, `page_index`, `page_size`, `extra`. Supports upstream list keys such as `items`, `records`, `rows`, and `tokens`. |
| `TokenSearchResponse` | Alias for `TokenListResponse<TokenSummary>`. |
| `TokenRankingResponse` | Alias for `TokenListResponse<TokenRankingEntry>`. |
| `CompatibilityFields` | Preserves unknown upstream fields. Methods: `is_empty`, `contains_key`, `keys`, `string`, `number`. |
| `ApiEnvelope<T>` | Public envelope model with `code`, `msg`, `message`, and `data`; methods `is_success`, `code_string`, `message_text`. |

## Token Creation

Token creation is split into preparation and submission. Preparation calls Four.meme APIs and prepares calldata. Submission broadcasts to TokenManager2.

### Preparation Methods

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `prepare_create_token` | `pub async fn prepare_create_token(&self, private_key: impl AsRef<str>, request: CreateTokenRequest) -> Result<CreateTokenApiOutput>` | External API side effect and RPC read; no chain broadcast. | Prepared create payload. |
| `prepare_create_token_with_signer` | `pub async fn prepare_create_token_with_signer(&self, signer: &(impl Signer + Sync), request: CreateTokenRequest) -> Result<CreateTokenApiOutput>` | External API side effect and RPC read; no chain broadcast. | Prepared create payload. |
| `login_with_signer` | `pub async fn login_with_signer(&self, signer: &(impl Signer + Sync)) -> Result<String>` | External API side effect; signs Four.meme login challenge. | Four.meme access token string. |

Preparation flow:

1. Validate `CreateTokenRequest`.
2. Sign Four.meme login challenge.
3. Upload image bytes if `CreateTokenImage::File` is used.
4. Resolve the selected raised token from published `/public/config` entries.
5. Build the create body with SDK-managed hidden fields.
6. Call `/private/token/create`.
7. Normalize `create_arg` and `signature` to `0x` hex.
8. Estimate required creation fee in wei.
9. Encode `TokenManager2.createToken(bytes,bytes)` calldata.

### Submission Methods

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `submit_create_token` | `pub async fn submit_create_token(&self, private_key: impl AsRef<str>, create_arg: impl AsRef<str>, signature: impl AsRef<str>, value: U256) -> Result<ConfirmedReceipt>` | Chain write. | Confirmed transaction receipt summary. |
| `submit_prepared_create_token` | `pub async fn submit_prepared_create_token(&self, private_key: impl AsRef<str>, prepared: &CreateTokenApiOutput) -> Result<ConfirmedReceipt>` | Chain write. | Confirmed transaction receipt summary. |

`submit_prepared_create_token` parses `prepared.creation_fee_wei` as `U256`. If `prepared.calldata` is non-empty, it must match canonical calldata generated from `create_arg` and `signature`; if it is empty, canonical calldata is generated.

### Create Request

`CreateTokenRequest` mirrors the official frontend form.

| Field | Type | Required | Effective Default | Validation / Mapping |
| --- | --- | --- | --- | --- |
| `image` | `CreateTokenImage` | Yes | - | URL must be HTTPS; file must be non-empty, <= 5 MB, and png/jpg/jpeg/gif/webp. Maps to `imgUrl` after optional upload. |
| `name` | `String` | Yes | - | Non-empty. Maps to API `name`. |
| `ticker_symbol` | `String` | Yes | - | Non-empty. Maps to API `shortName`. |
| `description` | `String` | Yes | - | Non-empty. Maps to API `desc`. |
| `raised_token` | `CreateRaisedToken` | Yes | - | `Bnb`, `Usdt`, or `Usd1` only. Runtime config supplies `raisedToken`, `symbol`, `totalSupply`, `raisedAmount`, and `saleRate`. |
| `website` | `Option<String>` | No | omitted | If present, must be non-empty HTTPS. Maps to `webUrl`. |
| `twitter` | `Option<String>` | No | omitted | If present, must be non-empty HTTPS with host `twitter.com` or `x.com`. Maps to `twitterUrl`. |
| `telegram` | `Option<String>` | No | omitted | If present, must be non-empty HTTPS with host `t.me`, `telegram.me`, or `telegram.org`. Maps to `telegramUrl`. |
| `label` | `Option<TokenLabel>` | No | `Meme` | Frontend tag exposed as `label`. Existing enum whitelist only. Maps to `label`. |
| `antisniper` | `Option<bool>` | No | `false` | `None` and `Some(false)` map to `rushMode: false`; `Some(true)` maps to `rushMode: true`. |
| `token_tax_info` | `Option<TokenTaxInfo>` | No | tax disabled | `None` sends `feePlan: false` and omits `tokenTaxInfo`; `Some` sends `feePlan: true` and validates tax config. |

SDK-managed hidden fields sent to Four.meme create API:

| API Field | Value |
| --- | --- |
| `preSale` | `"0"` |
| `reserveRate` | `0` |
| `launchTime` | current epoch milliseconds |
| `funGroup` | `false` |
| `lpTradingFee` | `0.0025` |
| `clickFun` | `false` |
| `dexType` | `"PANCAKE_SWAP"` |
| `onlyMPC` | `false` |
| `rushMode` | from `antisniper` |
| `feePlan` | `token_tax_info.is_some()` |

### Create Types

| Type | Values / Fields | Notes |
| --- | --- | --- |
| `CreateRaisedToken` | `Bnb`, `Usdt`, `Usd1`; methods `bnb`, `usdt`, `usd1`, `as_api_symbol` | Symbols serialize as `BNB`, `USDT`, and `USD1`. |
| `CreateTokenImage` | `Url(String)`, `File { file_name, bytes, content_type }`; constructors `file`, `file_with_content_type`; method `validate` | File `content_type`, when provided, must match extension MIME type. |
| `TokenLabel` | `Meme`, `Ai`, `Defi`, `Games`, `Infra`, `DeSci`, `Social`, `Depin`, `Charity`, `Others`; method `as_api_str` | `TryFrom<&str>` accepts case-insensitive known labels, including `de-sci` and `desci`. |
| `TokenTaxInfo` | `fee_rate`, `burn_rate`, `divide_rate`, `liquidity_rate`, `recipient_rate`, `recipient_address`, `min_sharing`; method `validate` | Fee rate must be `1`, `3`, `5`, or `10`; allocation rates must sum to `100`; `recipient_address` is required and must be a valid EVM address when `recipient_rate > 0`; when `recipient_rate == 0`, it may be absent or empty, but any non-empty value must still be a valid EVM address; `min_sharing` must be `d * 10^n`, `n >= 5`, `1 <= d <= 9`. |
| `CreateTokenApiOutput` | `create_arg`, `signature`, `creation_fee_wei`, `calldata`; method `expected_calldata` | Official API returns only create arg and signature; SDK adds fee estimate and calldata. |
| `CreateTokenResult` | `api: CreateTokenApiOutput`, `tx_hash: B256` | Public aggregate type; current high-level methods return `CreateTokenApiOutput` or `ConfirmedReceipt` directly. |

### Calldata Helpers

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `api::encode_create_token_calldata` | `pub fn encode_create_token_calldata(create_arg: impl AsRef<str>, signature: impl AsRef<str>) -> Result<Bytes>` | Pure helper | Encoded `TokenManager2.createToken(bytes,bytes)` calldata. |
| `CreateTokenApiOutput::expected_calldata` | `pub fn expected_calldata(&self) -> Result<Bytes>` | Pure helper | Canonical calldata for this prepared payload. |

`encode_create_token_calldata` accepts hex with or without `0x`, or base64 payloads, and normalizes them before ABI encoding.

## Trading And Transfers

### Read And Plan Methods

| API | Signature | Side Effects | Returns | Validation |
| --- | --- | --- | --- | --- |
| `get_token_info` | `pub async fn get_token_info(&self, token: Address) -> Result<TokenInfo>` | RPC read | TokenManagerHelper3 state. | None beyond contract call. |
| `quote_buy` | `pub async fn quote_buy(&self, token: Address, amount: U256, funds: U256) -> Result<BuyQuote>` | RPC read | Buy quote. | Exactly one of `amount` or `funds` must be non-zero. |
| `plan_buy` | `pub async fn plan_buy(&self, token: Address, mode: BuyMode) -> Result<BuyPlan>` | RPC read | Quote-first buy plan. | `BuyMode` amounts must be non-zero; token version must be `2`; quote manager must match token info manager. |
| `quote_sell` | `pub async fn quote_sell(&self, token: Address, amount: U256) -> Result<SellQuote>` | RPC read | Sell quote. | `amount` must be non-zero and aligned to `SELL_AMOUNT_GWEI_GRANULARITY`. |
| `plan_sell` | `pub async fn plan_sell(&self, token: Address, amount: U256, min_funds: Option<U256>) -> Result<SellPlan>` | RPC read | Quote-first sell plan. | Sell amount validation; `min_funds` cannot be `Some(0)`; token version must be `2`. |
| `get_tax_token_info` | `pub async fn get_tax_token_info(&self, token: Address) -> Result<TaxTokenInfo>` | RPC read | Tax-token fee/distribution config. | None beyond contract calls. |

### Write Methods

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `execute_buy` | `pub async fn execute_buy(&self, private_key: impl AsRef<str>, token: Address, mode: BuyMode) -> Result<ConfirmedReceipt>` | Chain write | Execution receipt only. |
| `execute_buy_with_plan` | `pub async fn execute_buy_with_plan(&self, private_key: impl AsRef<str>, token: Address, mode: BuyMode) -> Result<BuyExecutionResult>` | Chain write | Plan, optional approval receipt, and execution receipt. |
| `approve_buy` | `pub async fn approve_buy(&self, private_key: impl AsRef<str>, plan: &BuyPlan) -> Result<Option<TradeApprovalReceipt>>` | Chain write when approval exists | Optional approval receipt. |
| `execute_buy_plan` | `pub async fn execute_buy_plan(&self, private_key: impl AsRef<str>, plan: &BuyPlan) -> Result<TradeExecutionReceipt>` | Chain write | Execution receipt. |
| `execute_sell` | `pub async fn execute_sell(&self, private_key: impl AsRef<str>, token: Address, amount: U256, min_funds: Option<U256>) -> Result<ConfirmedReceipt>` | Chain write | Execution receipt only. |
| `execute_sell_with_plan` | `pub async fn execute_sell_with_plan(&self, private_key: impl AsRef<str>, token: Address, amount: U256, min_funds: Option<U256>) -> Result<SellExecutionResult>` | Chain write | Plan, approval receipt, and execution receipt. |
| `approve_sell` | `pub async fn approve_sell(&self, private_key: impl AsRef<str>, plan: &SellPlan) -> Result<TradeApprovalReceipt>` | Chain write | ERC-20 approval receipt. |
| `execute_sell_plan` | `pub async fn execute_sell_plan(&self, private_key: impl AsRef<str>, plan: &SellPlan) -> Result<TradeExecutionReceipt>` | Chain write | Sell execution receipt. |
| `send_asset` | `pub async fn send_asset(&self, private_key: impl AsRef<str>, to: Address, amount: U256, asset: Asset) -> Result<ConfirmedReceipt>` | Chain write | Native BNB or ERC-20 transfer receipt. |

Write-method notes:

- All write methods derive a signer from the provided private key and wait for receipt confirmation.
- Receipt status failures are returned as `SdkError`.
- `send_asset` rejects zero `amount`.
- `execute_*_plan` and approval helpers verify stored calldata against canonical calldata before submission.

### Trading Types

| Type | Important Fields / Variants |
| --- | --- |
| `TokenInfo` | `version`, `token_manager`, optional `quote`, `last_price`, `trading_fee_rate`, `min_trading_fee`, `launch_time`, `offers`, `max_offers`, `funds`, `max_funds`, `liquidity_added`. |
| `BuyQuote` | `token_manager`, optional `quote`, `estimated_amount`, `estimated_cost`, `estimated_fee`, `amount_msg_value`, `amount_approval`, `amount_funds`. |
| `SellQuote` | `token_manager`, optional `quote`, `funds`, `fee`. |
| `TaxTokenInfo` | `fee_rate_bps`, `fee_rate_percent`, distribution rates, `min_dispatch`, `min_share`, optional `quote`, optional `founder`. |
| `BuyMode` | `FixedAmount { amount, max_funds }` or `FixedFunds { funds, min_amount }`; methods `validate` and `quote_inputs`. |
| `TradeApproval` | `token`, `spender`, `amount`, `calldata`; method `expected_calldata`. |
| `BuyExecutionPlan` | `FixedAmount` or `FixedFunds` execution with transaction `value` and calldata; methods `expected_calldata` and `value`. |
| `BuyPlan` | `token`, `token_manager`, `mode`, `quote`, optional `approval`, `execution`. |
| `SellExecutionPlan` | `token`, `value`, `amount`, optional `min_funds`, `calldata`; method `expected_calldata`. |
| `SellPlan` | `token`, `token_manager`, `quote`, `approval`, `execution`. |
| `TradeApprovalReceipt` | `approval`, `receipt`. |
| `TradeExecutionReceipt` | `token`, `token_manager`, `value`, `receipt`. |
| `BuyExecutionResult` | `plan`, optional approval receipt, execution receipt. |
| `SellExecutionResult` | `plan`, approval receipt, execution receipt. |
| `Asset` | `Native` or `Erc20(Address)`. |
| `ConfirmedReceipt` | `tx_hash`, optional `block_number`, `gas_used`. |

### Sell Amount Helpers

| API | Signature | Side Effects | Description |
| --- | --- | --- | --- |
| `SELL_AMOUNT_GWEI_GRANULARITY` | `pub const SELL_AMOUNT_GWEI_GRANULARITY: u64 = 1_000_000_000` | Pure constant | Required raw token unit granularity for sells. |
| `align_sell_amount_down` | `pub fn align_sell_amount_down(amount: U256) -> U256` | Pure helper | Rounds amount down to valid granularity. |
| `is_sell_amount_aligned` | `pub fn is_sell_amount_aligned(amount: U256) -> bool` | Pure helper | Checks sell granularity. |
| `validate_sell_amount` | `pub fn validate_sell_amount(amount: U256) -> Result<()>` | Pure helper | Rejects zero or non-aligned sell amount. |

### Trading Calldata Helpers

These helpers are public through `four_meme_sdk::trade`.

| API | Signature | Returns |
| --- | --- | --- |
| `encode_approval_calldata` | `pub fn encode_approval_calldata(spender: Address, amount: U256) -> Bytes` | ERC-20 `approve(address,uint256)` calldata. |
| `encode_buy_token_calldata` | `pub fn encode_buy_token_calldata(token: Address, amount: U256, max_funds: U256) -> Bytes` | TokenManager2 `buyToken(address,uint256,uint256)` calldata. |
| `encode_buy_token_amap_calldata` | `pub fn encode_buy_token_amap_calldata(token: Address, funds: U256, min_amount: U256) -> Bytes` | TokenManager2 `buyTokenAMAP(address,uint256,uint256)` calldata. |
| `encode_sell_token_calldata` | `pub fn encode_sell_token_calldata(token: Address, amount: U256, min_funds: Option<U256>) -> Bytes` | TokenManager2 sell calldata; uses the `minFunds` overload when present. |

## Events

### Event Queries

| API | Signature | Side Effects | Returns | Validation |
| --- | --- | --- | --- | --- |
| `recent_events` | `pub async fn recent_events(&self, block_count: u64) -> Result<Vec<TokenEvent>>` | RPC read | Decoded recent TokenManager2 events. | Uses latest block and saturating subtraction. |
| `events` | `pub async fn events(&self, from_block: u64, to_block: Option<u64>) -> Result<Vec<TokenEvent>>` | RPC read | Decoded events over a range. | Default chunk size is 2,000 blocks. |
| `events_with_chunk_size` | `pub async fn events_with_chunk_size(&self, from_block: u64, to_block: Option<u64>, chunk_size: u64) -> Result<Vec<TokenEvent>>` | RPC read | Decoded events over chunked ranges. | Rejects `from_block > to_block` and `chunk_size == 0`; `to_block: None` reads latest block. |

### Event Parsers

| API | Signature | Side Effects | Returns |
| --- | --- | --- | --- |
| `parse_created_token_from_receipt` | `pub fn parse_created_token_from_receipt(receipt: &TransactionReceipt) -> Result<CreatedToken>` | Pure helper | Decoded `TokenCreate` event or validation error. |
| `parse_created_token_from_log` | `pub fn parse_created_token_from_log(log: &Log) -> Option<CreatedToken>` | Pure helper | Decoded `TokenCreate` event when the log matches. |

### Event Types

| Type | Important Fields / Methods |
| --- | --- |
| `TokenEvent` | `metadata`, `kind`; method `event_name`. |
| `TokenEventMetadata` | Log address, block metadata, transaction metadata, log index, and removal flag. |
| `TokenManagerEvent` | `TokenCreate`, `TokenPurchase`, `TokenSale`, `LiquidityAdded`, `Raw`; methods `event_name`, `signature_hashes`. |
| `TokenCreateEvent` | `creator`, `token`, `request_id`, `name`, `symbol`, `total_supply`, `launch_time`, `launch_fee`. |
| `CreatedToken` | TokenCreate fields plus optional `transaction_hash` and `block_number`. |
| `TokenPurchaseEvent` | `token`, `account`, `price`, `amount`, `cost`, `fee`, `offers`, `funds`. |
| `TokenSaleEvent` | `token`, `account`, `price`, `amount`, `cost`, `fee`, `offers`, `funds`. |
| `LiquidityAddedEvent` | `base`, `offers`, `quote`, `funds`. |
| `RawTokenManagerEvent` | Unknown/raw event signature, address, topics, and data. |
| `EventBlockRange` | `from_block`, `to_block`; method `chunked(from_block, to_block, chunk_size)`. |

## EIP-8004 Agents

| API | Signature | Side Effects | Returns | Validation |
| --- | --- | --- | --- | --- |
| `eip8004_balance` | `pub async fn eip8004_balance(&self, owner: Address) -> Result<U256>` | RPC read | EIP-8004 NFT balance. | None beyond contract call. |
| `register_agent` | `pub async fn register_agent(&self, private_key: impl AsRef<str>, name: impl AsRef<str>, image_url: impl AsRef<str>, description: impl AsRef<str>) -> Result<AgentRegistration>` | Chain write | Transaction hash, registered agent id, and submitted agent URI. | Metadata validation; receipt status validation; Registered event must be present. |
| `build_agent_uri` | `pub fn build_agent_uri(metadata: &AgentMetadata) -> String` | Pure helper | Base64 `data:application/json` metadata URI. | Empty description becomes `I'm four.meme trading agent`. |

Types:

| Type | Fields / Methods |
| --- | --- |
| `AgentMetadata` | `name`, `image_url`, `description`; constructor `AgentMetadata::new(name, image_url, description)` trims fields and validates HTTPS image URL. |
| `AgentRegistration` | `tx_hash`, `agent_id`, `agent_uri`. |

## Wallet Helpers

| API | Signature | Side Effects | Returns | Validation |
| --- | --- | --- | --- | --- |
| `signer_from_private_key` | `pub fn signer_from_private_key(private_key: impl AsRef<str>) -> Result<PrivateKeySigner>` | Pure helper | Alloy private-key signer. | Trims input and accepts optional `0x`; parse errors do not expose the secret. |
| `assert_signer_address` | `pub fn assert_signer_address(signer: &impl Signer, expected: Address) -> Result<()>` | Pure helper | `Ok(())` when signer address matches. | Returns `WalletAddressMismatch` on mismatch. |

## Utility Helpers

These helpers are available under `four_meme_sdk::utils`.

| API | Signature | Side Effects | Description |
| --- | --- | --- | --- |
| `ZERO_ADDRESS` | `pub const ZERO_ADDRESS: Address = Address::ZERO` | Pure constant | Zero EVM address. |
| `WEI_DECIMALS` | `pub const WEI_DECIMALS: usize = 18` | Pure constant | BNB/wei decimal precision. |
| `parse_address` | `pub fn parse_address(value: impl AsRef<str>) -> Result<Address>` | Pure helper | Parses an EVM address. |
| `parse_u256` | `pub fn parse_u256(value: impl AsRef<str>) -> Result<U256>` | Pure helper | Parses an unsigned integer into `U256`. |
| `normalize_hex_or_base64` | `pub fn normalize_hex_or_base64(value: impl AsRef<str>) -> Result<Bytes>` | Pure helper | Accepts `0x` hex, bare hex, or base64 and returns bytes. |
| `optional_non_zero` | `pub fn optional_non_zero(address: Address) -> Option<Address>` | Pure helper | Converts zero address to `None`. |
| `validate_https_url` | `pub fn validate_https_url(field: &'static str, value: &str) -> Result<()>` | Pure helper | Requires HTTPS URL with host. |
| `validate_https_url_host` | `pub fn validate_https_url_host(field: &'static str, value: &str, allowed_hosts: &[&str]) -> Result<()>` | Pure helper | Requires HTTPS URL with a host from the allowlist. |
| `parse_bnb_to_wei` | `pub fn parse_bnb_to_wei(value: impl AsRef<str>) -> Result<U256>` | Pure helper | Parses decimal BNB into wei without floating-point rounding. |
| `parse_decimal_units` | `pub fn parse_decimal_units(value: impl AsRef<str>, decimals: usize) -> Result<U256>` | Pure helper | Parses a non-negative decimal string into smallest units for the requested precision. |

## Low-Level Contract Bindings

`four_meme_sdk::contracts` exposes generated Alloy bindings for supported contracts. This module is useful when an integration needs raw ABI access, but it is intentionally not expanded in this reference. Prefer high-level SDK APIs for validation, planning, receipt checking, and safety boundaries.
