use core::ops::Range;
use core::str::FromStr;

use http::StatusCode;
use sub60_endpoints_common::response::Status;
use sub60_endpoints_common::{EmailAddress, Timestamp};
use url::Url;

use crate::{InvoiceId, PaymentMethodId, Terms};

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Billing {
    pub billing_email: EmailAddress,
    pub default_payment_method_id: Option<PaymentMethodId>,
    pub base_plan: BasePlan,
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
pub struct AccountPlan {
    pub plan: Plan,
    /// What the account's current plan includes and charges.
    pub terms: Terms,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(untagged)]
pub enum Plan {
    Base(BasePlan),
    Paid(PaidPlan),
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum BasePlan {
    Free,
    Insider,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PaidPlan {
    Pro,
    Business,
    Enterprise,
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
pub struct Subscription {
    pub plan: PaidPlan,
    pub price: Money,
    /// The price of a GiB-month of cachestorage beyond the plan's included
    /// amount, or `None` if the subscription doesn't allow overages.
    pub storage_overage_price: Option<Money>,
    pub current_period: Range<Timestamp>,
    pub max_overage_bytes: u64,
    /// The plan the subscription renews to at the end of the current period, or
    /// `None` if the subscription ends with the current period, after which the
    /// account is back on the base plan. This differs from the
    /// [current plan](`Subscription::plan`) when downgrading to a less
    /// expensive paid plan.
    pub next_plan: Option<PaidPlan>,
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
pub struct Invoice {
    pub id: InvoiceId,
    pub created_at: Timestamp,
    pub reason: InvoiceReason,
    pub plan: PaidPlan,
    pub period: Range<Timestamp>,
    pub total: Money,
    pub due_at: Timestamp,
    #[serde(flatten)]
    pub status: InvoiceStatus,
    pub pdf_url: Url,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceReason {
    Start,
    Renewal,
    Upgrade,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum InvoiceStatus {
    Open {
        /// Open invoices can have a payment that was started but hasn't settled
        /// yet, e.g. a bank debit that takes a few days. This is the time that
        /// payment was started, or `None` if there isn't one.
        payment_pending_since: Option<Timestamp>,
    },
    Paid {
        paid_at: Timestamp,
    },
    Void {
        voided_at: Timestamp,
    },
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct Money {
    pub currency: Currency,
    /// The amount in the currency's smallest unit (e.g. cents for USD).
    pub amount: u64,
}

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Usd,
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
pub struct PaymentMethod {
    pub id: PaymentMethodId,
    #[serde(flatten)]
    pub kind: PaymentMethodKind,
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
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PaymentMethodKind {
    Card {
        /// The card's network, e.g. `visa` or `mastercard`.
        brand: String,
        /// The last four digits of the card's number.
        last4: String,
        expiration_month: u8,
        expiration_year: u16,
    },
}

/// A charge waiting for the customer to confirm it with Stripe
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct ChargeConfirmation {
    /// The client secret of the Stripe PaymentIntent the charge is confirmed
    /// with.
    pub client_secret: String,
}

/// A charge the customer's payment method declined.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub struct DeclinedCharge {
    pub reason: String,
}

/// The error returned when parsing text that isn't a [`BasePlan`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown base plan")]
pub struct BasePlanFromStrError;

/// The error returned when parsing text that isn't a [`Currency`]'s code.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown currency")]
pub struct CurrencyFromStrError;

/// The error returned when parsing text that isn't a [`PaidPlan`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown paid plan")]
pub struct PaidPlanFromStrError;

/// The error returned when parsing text that isn't an [`InvoiceReason`]'s
/// name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown invoice reason")]
pub struct InvoiceReasonFromStrError;

impl BasePlan {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Insider => "insider",
        }
    }
}

impl PaidPlan {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pro => "pro",
            Self::Business => "business",
            Self::Enterprise => "enterprise",
        }
    }
}

impl Invoice {
    pub fn is_overdue(&self, now: Timestamp) -> bool {
        match self.status {
            InvoiceStatus::Open { payment_pending_since } => {
                self.due_at < now
                    && payment_pending_since.is_none_or(|since| {
                        // We only allow in-flight payments to hold off an
                        // overdue status if they're started by the due date,
                        // otherwise trying to pay over and over with a method
                        // that takes days to settle would postpone it forever.
                        since > self.due_at
                    })
            },
            InvoiceStatus::Paid { .. } | InvoiceStatus::Void { .. } => false,
        }
    }
}

impl InvoiceReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Renewal => "renewal",
            Self::Upgrade => "upgrade",
        }
    }
}

impl Currency {
    /// Returns the currency's [ISO 4217] code.
    ///
    /// [ISO 4217]: https://en.wikipedia.org/wiki/ISO_4217
    pub const fn iso_code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
        }
    }
}

impl FromStr for BasePlan {
    type Err = BasePlanFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [Self::Free, Self::Insider]
            .into_iter()
            .find(|plan| plan.as_str() == name)
            .ok_or(BasePlanFromStrError)
    }
}

impl FromStr for PaidPlan {
    type Err = PaidPlanFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [Self::Pro, Self::Business, Self::Enterprise]
            .into_iter()
            .find(|plan| plan.as_str() == name)
            .ok_or(PaidPlanFromStrError)
    }
}

impl FromStr for InvoiceReason {
    type Err = InvoiceReasonFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [Self::Start, Self::Renewal, Self::Upgrade]
            .into_iter()
            .find(|reason| reason.as_str() == name)
            .ok_or(InvoiceReasonFromStrError)
    }
}

impl FromStr for Currency {
    type Err = CurrencyFromStrError;

    fn from_str(iso_code: &str) -> Result<Self, Self::Err> {
        [Self::Usd]
            .into_iter()
            .find(|currency| currency.iso_code() == iso_code)
            .ok_or(CurrencyFromStrError)
    }
}

impl core::error::Error for BasePlanFromStrError {}

impl core::error::Error for PaidPlanFromStrError {}

impl core::error::Error for InvoiceReasonFromStrError {}

impl core::error::Error for CurrencyFromStrError {}

impl Status for DeclinedCharge {
    const STATUS: StatusCode = StatusCode::PAYMENT_REQUIRED;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_name_round_trips<T>(value: T, name: &str)
    where
        T: FromStr<Err: core::fmt::Debug>
            + serde::Serialize
            + PartialEq
            + core::fmt::Debug,
    {
        assert_eq!(serde_json::to_value(&value).unwrap(), name);
        assert_eq!(name.parse::<T>().unwrap(), value);
    }

    #[test]
    fn plans_round_trip() {
        for plan in [BasePlan::Free, BasePlan::Insider] {
            assert_name_round_trips(plan, plan.as_str());
        }

        for plan in [PaidPlan::Pro, PaidPlan::Business, PaidPlan::Enterprise] {
            assert_name_round_trips(plan, plan.as_str());
        }
    }

    #[test]
    fn plan_serializes_as_its_name() {
        for (plan, name) in [
            (Plan::Base(BasePlan::Insider), "insider"),
            (Plan::Paid(PaidPlan::Pro), "pro"),
        ] {
            assert_eq!(serde_json::to_value(plan).unwrap(), name);
            assert_eq!(
                serde_json::from_value::<Plan>(name.into()).unwrap(),
                plan
            );
        }
    }

    #[test]
    fn invoice_reason_round_trips() {
        for reason in [
            InvoiceReason::Start,
            InvoiceReason::Renewal,
            InvoiceReason::Upgrade,
        ] {
            assert_name_round_trips(reason, reason.as_str());
        }
    }

    #[test]
    fn currency_round_trips() {
        assert_name_round_trips(Currency::Usd, "USD");
    }

    #[test]
    fn unknown_names_dont_parse() {
        assert_eq!("Pro".parse::<PaidPlan>(), Err(PaidPlanFromStrError));
        assert_eq!("free".parse::<PaidPlan>(), Err(PaidPlanFromStrError));
        assert_eq!("pro".parse::<BasePlan>(), Err(BasePlanFromStrError));
        assert_eq!(
            "cycle".parse::<InvoiceReason>(),
            Err(InvoiceReasonFromStrError)
        );
        assert_eq!("EUR".parse::<Currency>(), Err(CurrencyFromStrError));
        assert_eq!("usd".parse::<Currency>(), Err(CurrencyFromStrError));
    }
}
