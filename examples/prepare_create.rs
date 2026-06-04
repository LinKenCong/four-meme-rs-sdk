mod common;

use four_meme_sdk::types::{CreateRaisedToken, CreateTokenImage, CreateTokenRequest, TokenLabel};
use four_meme_sdk::wallet::signer_from_private_key;

#[tokio::main]
async fn main() -> four_meme_sdk::Result<()> {
    if !common::opt_in_enabled(common::ENABLE_PREPARE_CREATE_ENV) {
        common::skip_prepare_create_example();
        return Ok(());
    }

    let Some(private_key) = common::example_private_key() else {
        common::skip_prepare_create_example();
        return Ok(());
    };

    let sdk = common::build_read_only_sdk()?;
    let signer = signer_from_private_key(private_key)?;
    let request = CreateTokenRequest {
        image: CreateTokenImage::Url("https://example.com/token.png".to_string()),
        name: "Example Token".to_string(),
        ticker_symbol: "EXAMPLE".to_string(),
        description: "Compile-checked example token. Do not submit on mainnet.".to_string(),
        raised_token: CreateRaisedToken::Bnb,
        website: Some("https://example.com".to_string()),
        twitter: None,
        telegram: None,
        label: Some(TokenLabel::Meme),
        antisniper: None,
        token_tax_info: None,
    };

    let prepared = sdk
        .prepare_create_token_with_signer(&signer, request)
        .await?;
    println!("creation fee wei: {}", prepared.creation_fee_wei);
    println!("create arg bytes: {}", prepared.create_arg.len());
    println!("signature bytes: {}", prepared.signature.len());

    Ok(())
}
