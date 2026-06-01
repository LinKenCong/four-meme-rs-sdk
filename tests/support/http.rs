#![allow(dead_code)]

use four_meme_sdk::{FourMemeSdk, SdkConfig};
use httpmock::{Method, Mock, MockServer};
use serde_json::Value;

pub struct MockFourMemeApi {
    server: MockServer,
}

impl MockFourMemeApi {
    pub fn start() -> Self {
        Self {
            server: MockServer::start(),
        }
    }

    pub fn sdk(&self) -> FourMemeSdk {
        FourMemeSdk::new(SdkConfig::new().with_api_base(self.base_url()))
            .expect("mock SDK config should be valid")
    }

    pub fn sdk_with_mock_rpc(&self) -> FourMemeSdk {
        FourMemeSdk::new(
            SdkConfig::new()
                .with_api_base(self.base_url())
                .with_rpc_url(self.base_url()),
        )
        .expect("mock SDK config should be valid")
    }

    pub fn get_json(&self, path: &str, body: Value) -> Mock<'_> {
        self.server.mock(|when, then| {
            when.method(Method::GET).path(path);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn get_json_with_query(&self, path: &str, query: (&str, String), body: Value) -> Mock<'_> {
        self.server.mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .query_param(query.0, query.1);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn post_json(&self, path: &str, body: Value) -> Mock<'_> {
        self.server.mock(|when, then| {
            when.method(Method::POST).path(path);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn post_json_matching(&self, path: &str, partial: Value, body: Value) -> Mock<'_> {
        let partial = partial.to_string();
        self.server.mock(move |when, then| {
            when.method(Method::POST)
                .path(path)
                .json_body_partial(partial);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn post_json_with_access(&self, path: &str, access_token: &str, body: Value) -> Mock<'_> {
        let access_token = access_token.to_string();
        self.server.mock(move |when, then| {
            when.method(Method::POST)
                .path(path)
                .header("meme-web-access", access_token);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn post_json_with_access_matching(
        &self,
        path: &str,
        access_token: &str,
        partial: Value,
        body: Value,
    ) -> Mock<'_> {
        let access_token = access_token.to_string();
        let partial = partial.to_string();
        self.server.mock(move |when, then| {
            when.method(Method::POST)
                .path(path)
                .header("meme-web-access", access_token)
                .json_body_partial(partial);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    pub fn post_rpc_call(&self, request_substring: &str, body: Value) -> Mock<'_> {
        let request_substring = request_substring.to_string();
        self.server.mock(move |when, then| {
            when.method(Method::POST)
                .path("/")
                .body_contains(r#""method":"eth_call""#)
                .body_contains(request_substring);
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    fn base_url(&self) -> String {
        self.server.base_url()
    }
}
