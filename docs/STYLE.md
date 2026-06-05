# Documentation Style Guide

This guide defines the public documentation style for `four_meme_sdk`.

## Goals

- Make SDK behavior clear before users send network requests or chain transactions.
- Keep README concise and move durable details into `docs/`.
- Keep Markdown docs, Rustdoc, examples, and tests aligned.
- Keep the structure ready for a future mdBook or static documentation site.

## Language

- Write public documentation in English.
- Use Chinese only in internal planning notes, issue discussions, or user-specific replies.
- Prefer short, direct sentences. Avoid marketing language.
- Use `four_meme_sdk` for the crate name and Four.meme for the upstream product name.

## Information Architecture

Use the Diataxis model:

- Tutorial: learning-oriented, step-by-step paths for first-time users.
- How-to guide: task-oriented recipes, such as creating a token or planning a buy.
- Reference: complete interface contracts, inputs, outputs, defaults, and validation.
- Explanation: design rationale, safety model, and integration tradeoffs.

Recommended layout:

```text
README.md
examples/
docs/
  STYLE.md
  quickstart.md
  guides/
  reference/
    api.md
  explanations/
```

## README Rules

- README is the landing page, not the full manual.
- Keep installation, status, safety, a minimal quickstart, and links to deeper docs.
- Do not duplicate long API tables that belong in `docs/reference/`.
- Prefer linking to compile-checked examples under `examples/` instead of pasting large snippets.
- If README mentions a field or method, use the exact Rust identifier.

## API Reference Template

Document each SDK-facing API with this shape when practical:

````md
## method_or_function

Purpose:
Short statement of what the API does.

Signature:
```rust
pub async fn example(&self, input: Input) -> Result<Output>
```

Side Effects:
- One of: pure helper, no network, REST read, external API side effect, RPC read, or chain write.
- State whether the method broadcasts a transaction.

Inputs:
| Parameter | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |

Returns:
| Field | Type | Description |
| --- | --- | --- |

Validation:
- Important SDK-side validation, defaults, and units.

Errors:
- Common `SdkError` variants or failure classes.

Example:
See `examples/example_name.rs`.
````

For grouped APIs, a compact table is acceptable if every method still has purpose, side effect, input, output, and validation coverage.

## Safety Labels

Use these labels consistently:

| Label | Meaning |
| --- | --- |
| Pure helper | No network, no signer, no transaction. |
| No network | Constructs SDK state or validates input without network calls. |
| REST read | Calls a Four.meme read endpoint. |
| External API side effect | Calls private upstream APIs, signs an API login challenge, uploads files, or creates server-side prepared payloads without broadcasting a chain transaction. |
| RPC read | Calls a BSC RPC endpoint or contract view. |
| Chain write | Broadcasts a BSC transaction and waits for receipt validation. |

Methods named `prepare_*`, quote methods, planning methods, REST reads, and event reads do not broadcast transactions. Methods named `submit_*`, `execute_*`, `approve_*`, `send_*`, or `register_*` can broadcast irreversible BSC transactions.

## Units, Defaults, And Validation

- Always state whether amounts are raw token units, wei, BNB decimals, basis points, percentages, or API strings.
- Always state default values for request types and optional fields.
- Always document SDK validation for external input.
- For `U256`, say whether the value is a raw chain unit or an application-level amount.
- For boolean or `Option<T>` fields, document the effective behavior of `None`.
- For URLs, document required schemes and host restrictions.

## Token Creation Docs

Token creation docs must state:

- The public request mirrors the official frontend form.
- Required fields are image, token name, ticker symbol, description, and raised token.
- `CreateRaisedToken` is limited to `Bnb`, `Usdt`, and `Usd1`.
- `raisedAmount`, `totalSupply`, `saleRate`, and `symbol` come from published `/public/config`, not SDK constants.
- `CreateTokenImage::Url` passes a URL; `CreateTokenImage::File` uploads bytes before create preparation.
- `token_tax_info: None` disables tax and omits `tokenTaxInfo`; `Some(TokenTaxInfo)` enables tax and sends the tax body.
- `antisniper: None` and `Some(false)` both map to `rushMode: false`; `Some(true)` maps to `rushMode: true`.

## Rustdoc Rules

- Public structs, enums, methods, and important fields should have Rustdoc when they are part of the intended SDK surface.
- Rustdoc should explain behavior and safety boundaries, not restate obvious names.
- Keep examples compile-friendly when included in Rustdoc.
- Use Markdown docs for long tables and guides; use Rustdoc for API-adjacent explanations.

## Examples

- Prefer examples in `examples/` so `cargo check --examples --all-features` validates them.
- Docs may include short snippets, but long examples should link to `examples/`.
- Examples that can broadcast transactions must require explicit environment opt-in and should target local forks by default.
- Never include real private keys, API tokens, seed phrases, private RPC URLs, or funded wallet details.

## Generated Contracts

The `contracts` module exposes generated Alloy bindings as a low-level escape hatch. Main documentation should mention it exists, but should not enumerate generated ABI internals. Prefer documenting the high-level SDK methods that wrap those bindings.

## Accuracy Rules

- Do not describe guessed Four.meme behavior as fact.
- If behavior is derived from SDK code, say so.
- If behavior depends on upstream `/public/config`, state that it is resolved at runtime.
- When a doc claim changes, update the matching example or reference table in the same pull request.
