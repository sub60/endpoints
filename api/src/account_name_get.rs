//! The `GET /account-names/{name}` endpoint.
//!
//! Gets an account name's availability.

use http::{Method, StatusCode};
use sub60_endpoint::format::Json;
use sub60_endpoint::{PathParams, error};
use sub60_types::{AccountNameFromStrError, AccountSummary};

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(Debug, Clone, PartialEq, Eq, PathParams)]
#[route("/account-names/{name}")]
pub struct Path {
    pub name: String,
}

#[derive(
    Debug, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
#[status(StatusCode::OK)]
pub struct Response(pub NameAvailability);

#[derive(
    Debug,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum NameAvailability {
    Available,
    Taken { account: AccountSummary },
    Invalid(AccountNameFromStrError),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::GET;

    type Head = Path;
    type Body = ();
    type Response = Result<Response, error::Internal>;
}

#[cfg(test)]
mod tests {
    use super::{AccountNameFromStrError, NameAvailability};

    #[test]
    fn invalid_serializes_the_reason_next_to_the_status() {
        let availability = NameAvailability::Invalid(
            AccountNameFromStrError::InvalidCharacter {
                character: '!',
                offset: 3,
            },
        );

        let json = serde_json::json!({
            "status": "invalid",
            "code": "invalid_character",
            "details": { "character": "!", "offset": 3 },
        });

        assert_eq!(serde_json::to_value(&availability).unwrap(), json);
        assert_eq!(
            serde_json::from_value::<NameAvailability>(json).unwrap(),
            availability,
        );
    }
}
