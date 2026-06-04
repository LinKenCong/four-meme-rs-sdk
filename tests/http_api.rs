mod support;

use alloy::primitives::Address;
use four_meme_sdk::{
    CreateRaisedToken, CreateTokenApiOutput, CreateTokenImage, CreateTokenRequest, Result,
    SdkError, TokenTaxInfo, api::encode_create_token_calldata, signer_from_private_key,
};
use serde_json::json;
use support::fixtures::{
    TEST_TOKEN_ADDRESS, api_error_envelope, public_config_envelope, token_detail_response,
    token_search_response,
};
use support::http::MockFourMemeApi;

#[tokio::test]
async fn public_config_reads_mocked_envelope_without_network() -> Result<()> {
    let api = MockFourMemeApi::start();
    let mock = api.get_json("/public/config", public_config_envelope());
    let config = api.sdk().public_config().await?;

    mock.assert();
    assert_eq!(config.len(), 3);
    assert_eq!(config.raised_tokens()[0].symbol, "BNB");
    assert_eq!(config.raised_tokens()[0].status.as_deref(), Some("PUBLISH"));
    Ok(())
}

#[tokio::test]
async fn token_search_posts_request_to_mock_server() -> Result<()> {
    let api = MockFourMemeApi::start();
    let mock = api.post_json("/public/token/search", token_search_response());
    let response = api
        .sdk()
        .token_search(&four_meme_sdk::types::TokenSearchRequest::default())
        .await?;

    mock.assert();
    assert_eq!(response.total, Some(1));
    assert_eq!(response.list[0].symbol.as_deref(), Some("BNB"));
    Ok(())
}

#[tokio::test]
async fn token_detail_uses_private_detail_path() -> Result<()> {
    let api = MockFourMemeApi::start();
    let token = TEST_TOKEN_ADDRESS
        .parse::<Address>()
        .expect("valid address");
    let mock = api.get_json_with_query(
        "/private/token/get/v2",
        ("address", token.to_string()),
        token_detail_response(),
    );
    let response = api.sdk().token_detail(token).await?;

    mock.assert();
    assert_eq!(response.token_address.as_deref(), Some(TEST_TOKEN_ADDRESS));
    Ok(())
}

#[tokio::test]
async fn api_errors_preserve_code_and_body() {
    let api = MockFourMemeApi::start();
    let mock = api.get_json("/public/config", api_error_envelope());
    let error = api
        .sdk()
        .public_config()
        .await
        .expect_err("mocked API error should fail");

    mock.assert();
    match error {
        SdkError::RestBusiness { code, context, .. } => {
            assert_eq!(code, "40001");
            assert!(context.to_string().contains("validation failed"));
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[tokio::test]
async fn token_rankings_posts_request_to_mock_server() -> Result<()> {
    let api = MockFourMemeApi::start();
    let mock = api.post_json(
        "/public/token/ranking",
        json!({
            "code": "0",
            "data": {
                "items": [{ "symbol": "BNB" }]
            }
        }),
    );
    let response = api
        .sdk()
        .token_rankings(&four_meme_sdk::types::RankingRequest::new("marketCap"))
        .await?;

    mock.assert();
    assert_eq!(response.list[0].symbol.as_deref(), Some("BNB"));
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_with_signer_uses_external_signer_and_uploads_file() -> Result<()> {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key)?;
    let access_token = "test-access-token";

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let upload_mock = api.post_json_with_access(
        "/private/token/upload",
        access_token,
        json!({ "code": "0", "data": "https://cdn.example/token.png" }),
    );
    let config_mock = api.get_json("/public/config", public_config_envelope());
    let create_mock = api.post_json_with_access_matching(
        "/private/token/create",
        access_token,
        json!({
            "name": "Example Token",
            "shortName": "EXAMPLE",
            "desc": "Prepared by mocked API tests.",
            "imgUrl": "https://cdn.example/token.png",
            "raisedToken": {
                "symbol": "BNB"
            },
            "symbol": "BNB",
            "preSale": "0",
            "reserveRate": 0,
            "funGroup": false,
            "label": "Meme",
            "lpTradingFee": 0.0025,
            "clickFun": false,
            "dexType": "PANCAKE_SWAP",
            "rushMode": false,
            "onlyMPC": false,
            "feePlan": false
        }),
        token_create_response(),
    );
    let launch_fee_mock = api.post_rpc_call("0x009523a2", rpc_u256_response(123));

    let request = create_token_request(CreateTokenImage::file_with_content_type(
        "token.png",
        vec![1, 2, 3],
        "image/png",
    ));
    let prepared = api
        .sdk_with_mock_rpc()
        .prepare_create_token_with_signer(&signer, request)
        .await?;

    nonce_mock.assert();
    login_mock.assert();
    upload_mock.assert();
    config_mock.assert();
    create_mock.assert();
    launch_fee_mock.assert();
    assert_prepared_payload(prepared, "123")?;
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_private_key_wrapper_keeps_existing_flow() -> Result<()> {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key)?;
    let access_token = "test-access-token";

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let config_mock = api.get_json("/public/config", public_config_envelope());
    let create_mock = api.post_json_with_access_matching(
        "/private/token/create",
        access_token,
        json!({
            "name": "Example Token",
            "shortName": "EXAMPLE",
            "imgUrl": "https://example.com/token.png",
            "preSale": "0",
            "label": "Meme",
            "rushMode": false,
            "feePlan": false
        }),
        token_create_response(),
    );
    let launch_fee_mock = api.post_rpc_call("0x009523a2", rpc_u256_response(456));

    let request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    let prepared = api
        .sdk_with_mock_rpc()
        .prepare_create_token(private_key.as_str(), request)
        .await?;

    nonce_mock.assert();
    login_mock.assert();
    config_mock.assert();
    create_mock.assert();
    launch_fee_mock.assert();
    assert_prepared_payload(prepared, "456")?;
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_can_select_usdt_raised_token() -> Result<()> {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key)?;
    let access_token = "test-access-token";

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let config_mock = api.get_json("/public/config", public_config_envelope());
    let create_mock = api.post_json_with_access_matching(
        "/private/token/create",
        access_token,
        json!({
            "raisedToken": {
                "symbol": "USDT"
            },
            "symbol": "USDT",
            "raisedAmount": 12000.0,
            "preSale": "0",
            "rushMode": false,
            "feePlan": false
        }),
        token_create_response(),
    );
    let launch_fee_mock = api.post_rpc_call("0x009523a2", rpc_u256_response(789));

    let mut request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    request.raised_token = CreateRaisedToken::Usdt;

    let prepared = api
        .sdk_with_mock_rpc()
        .prepare_create_token(private_key.as_str(), request)
        .await?;

    nonce_mock.assert();
    login_mock.assert();
    config_mock.assert();
    create_mock.assert();
    launch_fee_mock.assert();
    assert_prepared_payload(prepared, "789")?;
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_can_select_usd1_raised_token_and_enable_antisniper() -> Result<()> {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key)?;
    let access_token = "test-access-token";

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let config_mock = api.get_json("/public/config", public_config_envelope());
    let create_mock = api.post_json_with_access_matching(
        "/private/token/create",
        access_token,
        json!({
            "raisedToken": {
                "symbol": "USD1"
            },
            "symbol": "USD1",
            "raisedAmount": 12000.0,
            "rushMode": true
        }),
        token_create_response(),
    );
    let launch_fee_mock = api.post_rpc_call("0x009523a2", rpc_u256_response(321));

    let mut request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    request.raised_token = CreateRaisedToken::Usd1;
    request.antisniper = Some(true);

    let prepared = api
        .sdk_with_mock_rpc()
        .prepare_create_token(private_key.as_str(), request)
        .await?;

    nonce_mock.assert();
    login_mock.assert();
    config_mock.assert();
    create_mock.assert();
    launch_fee_mock.assert();
    assert_prepared_payload(prepared, "321")?;
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_enables_tax_when_tax_info_is_present() -> Result<()> {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key)?;
    let access_token = "test-access-token";

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let config_mock = api.get_json("/public/config", public_config_envelope());
    let create_mock = api.post_json_with_access_matching(
        "/private/token/create",
        access_token,
        json!({
            "feePlan": true,
            "tokenTaxInfo": {
                "feeRate": 5,
                "burnRate": 20,
                "divideRate": 30,
                "liquidityRate": 40,
                "recipientRate": 10,
                "recipientAddress": TEST_TOKEN_ADDRESS,
                "minSharing": 100000
            }
        }),
        token_create_response(),
    );
    let launch_fee_mock = api.post_rpc_call("0x009523a2", rpc_u256_response(654));

    let mut request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    request.token_tax_info = Some(TokenTaxInfo {
        fee_rate: 5,
        burn_rate: 20,
        divide_rate: 30,
        liquidity_rate: 40,
        recipient_rate: 10,
        recipient_address: Some(TEST_TOKEN_ADDRESS.to_string()),
        min_sharing: 100000,
    });

    let prepared = api
        .sdk_with_mock_rpc()
        .prepare_create_token(private_key.as_str(), request)
        .await?;

    nonce_mock.assert();
    login_mock.assert();
    config_mock.assert();
    create_mock.assert();
    launch_fee_mock.assert();
    assert_prepared_payload(prepared, "654")?;
    Ok(())
}

#[tokio::test]
async fn prepare_create_token_validates_request_before_private_key() {
    let api = MockFourMemeApi::start();
    let mut request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    request.name = " ".to_string();

    let error = api
        .sdk_with_mock_rpc()
        .prepare_create_token("not-a-private-key", request)
        .await
        .expect_err("invalid request should fail before private-key parsing");

    assert!(matches!(error, SdkError::MissingField("name")));
}

#[tokio::test]
async fn prepare_create_token_rejects_non_publish_selected_raised_token() {
    let api = MockFourMemeApi::start();
    let private_key = test_private_key();
    let signer = signer_from_private_key(&private_key).expect("test key is valid");
    let access_token = "test-access-token";
    let mut request = create_token_request(CreateTokenImage::Url(
        "https://example.com/token.png".to_string(),
    ));
    request.raised_token = CreateRaisedToken::Usdt;

    let nonce_mock = api.post_json_matching(
        "/private/user/nonce/generate",
        json!({
            "accountAddress": signer.address().to_string(),
            "verifyType": "LOGIN",
            "networkCode": "BSC"
        }),
        json!({ "code": "0", "data": "test-nonce" }),
    );
    let login_mock = api.post_json_matching(
        "/private/user/login/dex",
        json!({
            "verifyInfo": {
                "address": signer.address().to_string(),
                "verifyType": "LOGIN",
                "networkCode": "BSC"
            }
        }),
        json!({ "code": "0", "data": access_token }),
    );
    let config_mock = api.get_json(
        "/public/config",
        json!({
            "code": "0",
            "data": [
                {
                    "symbol": "BNB",
                    "symbolAddress": TEST_TOKEN_ADDRESS,
                    "totalAmount": "1000000000",
                    "totalBAmount": "18",
                    "saleRate": "0.8",
                    "status": "PUBLISH"
                },
                {
                    "symbol": "USDT",
                    "symbolAddress": "0x0000000000000000000000000000000000000002",
                    "totalAmount": "1000000000",
                    "totalBAmount": "12000",
                    "saleRate": "0.8",
                    "status": "INIT"
                }
            ]
        }),
    );

    let error = api
        .sdk_with_mock_rpc()
        .prepare_create_token(private_key.as_str(), request)
        .await
        .expect_err("non-published raised token should be rejected");

    nonce_mock.assert();
    login_mock.assert();
    config_mock.assert();
    assert!(matches!(
        error,
        SdkError::Validation {
            field: "raised_token",
            ..
        }
    ));
}

fn create_token_request(image: CreateTokenImage) -> CreateTokenRequest {
    CreateTokenRequest {
        image,
        name: "Example Token".to_string(),
        ticker_symbol: "EXAMPLE".to_string(),
        description: "Prepared by mocked API tests.".to_string(),
        raised_token: CreateRaisedToken::Bnb,
        website: None,
        twitter: None,
        telegram: None,
        label: None,
        antisniper: None,
        token_tax_info: None,
    }
}

fn test_private_key() -> String {
    format!("0x{}", "11".repeat(32))
}

fn token_create_response() -> serde_json::Value {
    json!({
        "code": "0",
        "data": {
            "createArg": "AQI=",
            "signature": "AwQ="
        }
    })
}

fn rpc_u256_response(value: u64) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "result": format!("0x{value:064x}")
    })
}

fn assert_prepared_payload(prepared: CreateTokenApiOutput, creation_fee_wei: &str) -> Result<()> {
    let expected_calldata = encode_create_token_calldata("0x0102", "0x0304")?;

    assert_eq!(prepared.create_arg, "0x0102");
    assert_eq!(prepared.signature, "0x0304");
    assert_eq!(prepared.creation_fee_wei, creation_fee_wei);
    assert_eq!(
        prepared.calldata,
        format!("0x{}", hex::encode(expected_calldata))
    );
    Ok(())
}
