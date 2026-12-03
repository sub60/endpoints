use crate::Money;

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Terms {
    pub price: Money,
    pub caches: CachesTerms,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct CachesTerms {
    /// The number of bytes of storage included in the plan.
    pub included_bytes: u64,
    /// The price of a GiB-month of storage beyond the included amount, or
    /// `None` if the plan has no overage.
    pub overage_price: Option<Money>,
    /// Whether the account can have private caches.
    pub allows_private: bool,
}
