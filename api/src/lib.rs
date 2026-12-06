//! The endpoints of `api.sub60.dev`.

extern crate alloc;
// The derive macros name `sub60_endpoints_common` as `sub60_endpoints`.
extern crate sub60_endpoints_common as sub60_endpoints;

mod account;
pub mod account_billing_get;
pub mod account_billing_invoice_list;
pub mod account_billing_payment_method_create;
pub mod account_billing_payment_method_list;
pub mod account_billing_plan_get;
pub mod account_billing_subscription_create;
pub mod account_billing_subscription_delete;
pub mod account_billing_subscription_get;
pub mod account_billing_subscription_preview;
pub mod account_billing_subscription_update;
pub mod account_billing_update;
pub mod account_cache_create;
pub mod account_cache_list;
pub mod account_create;
pub mod account_delete;
pub mod account_get;
pub mod account_grant_create;
pub mod account_grant_list;
pub mod account_name_get;
pub mod account_robot_create;
pub mod account_robot_list;
pub mod account_usage_get;
pub mod auth_github_actions_token;
pub mod auth_github_callback;
pub mod auth_github_login;
mod billing;
mod cache;
pub mod cache_delete;
pub mod cache_get;
pub mod cache_grant_create;
pub mod cache_grant_list;
pub mod cache_path_delete;
pub mod cache_path_get;
pub mod cache_path_list;
pub mod cache_update;
mod ci_binding;
pub mod ci_binding_delete;
pub mod ci_binding_update;
mod expiration;
mod grant;
pub mod grant_delete;
pub mod grant_update;
mod id;
pub mod invoice_pay;
pub mod invoice_pdf_get;
mod path_info;
pub mod payment_method_delete;
pub mod plan_list;
mod robot;
pub mod robot_ci_binding_create;
pub mod robot_ci_binding_list;
pub mod robot_delete;
pub mod robot_get;
pub mod robot_grant_list;
pub mod robot_token_create;
pub mod robot_token_delete;
pub mod robot_token_list;
pub mod robot_update;
mod session;
pub mod storage_size;
mod terms;
pub mod user_account_list;
pub mod user_delete;
pub mod user_get;
pub mod user_grant_list;
pub mod user_session_current_delete;
pub mod user_session_delete;
pub mod user_session_list;
mod user_token;
pub mod user_token_create;
pub mod user_token_delete;
pub mod user_token_list;
pub mod user_token_update;

pub use account::{Account, AccountKind, AccountSummary};
pub use billing::{
    AccountPlan,
    BasePlan,
    BasePlanFromStrError,
    Billing,
    ChargeConfirmation,
    Currency,
    CurrencyFromStrError,
    DeclinedCharge,
    Invoice,
    InvoiceReason,
    InvoiceReasonFromStrError,
    InvoiceStatus,
    Money,
    PaidPlan,
    PaidPlanFromStrError,
    Payment,
    PaymentMethod,
    PaymentMethodKind,
    Plan,
    Subscription,
};
pub use cache::{Cache, CacheUsage, InvalidPublicPermissions, PublicKey};
pub use ci_binding::{CiBinding, CiJobs};
pub use expiration::Expiration;
pub use grant::{
    ExistingGrant,
    Grant,
    InvalidGrantPermissions,
    Principal,
    Target,
};
pub use id::{
    AccountId,
    CacheId,
    CiBindingId,
    GrantId,
    IdFromBytesError,
    IdFromStrError,
    IdentityId,
    InvoiceId,
    PaymentMethodId,
    RobotId,
    RobotTokenId,
    SessionId,
    UserId,
    UserTokenId,
};
pub use path_info::PathInfo;
pub use robot::{Robot, RobotToken};
pub use session::Session;
pub use terms::{CachesTerms, Charges, PaymentTerms, Terms};
pub use user_token::UserToken;

/// Calls the visitor on each of the API's endpoints.
#[expect(clippy::too_many_lines)]
pub fn visit_endpoints<V: sub60_endpoints_common::EndpointVisitor>(
    visitor: &mut V,
) {
    visitor.visit::<account_billing_get::Endpoint>();
    visitor.visit::<account_billing_invoice_list::Endpoint>();
    visitor.visit::<account_billing_payment_method_create::Endpoint>();
    visitor.visit::<account_billing_payment_method_list::Endpoint>();
    visitor.visit::<account_billing_plan_get::Endpoint>();
    visitor.visit::<account_billing_subscription_create::Endpoint>();
    visitor.visit::<account_billing_subscription_delete::Endpoint>();
    visitor.visit::<account_billing_subscription_get::Endpoint>();
    visitor.visit::<account_billing_subscription_preview::Endpoint>();
    visitor.visit::<account_billing_subscription_update::Endpoint>();
    visitor.visit::<account_billing_update::Endpoint>();
    visitor.visit::<account_cache_create::Endpoint>();
    visitor.visit::<account_cache_list::Endpoint>();
    visitor.visit::<account_create::Endpoint>();
    visitor.visit::<account_delete::Endpoint>();
    visitor.visit::<account_get::Endpoint>();
    visitor.visit::<account_grant_create::Endpoint>();
    visitor.visit::<account_grant_list::Endpoint>();
    visitor.visit::<account_name_get::Endpoint>();
    visitor.visit::<account_robot_create::Endpoint>();
    visitor.visit::<account_robot_list::Endpoint>();
    visitor.visit::<account_usage_get::Endpoint>();
    visitor.visit::<auth_github_actions_token::Endpoint>();
    visitor.visit::<auth_github_callback::Endpoint>();
    visitor.visit::<auth_github_login::Endpoint>();
    visitor.visit::<cache_delete::Endpoint>();
    visitor.visit::<cache_get::Endpoint>();
    visitor.visit::<cache_grant_create::Endpoint>();
    visitor.visit::<cache_grant_list::Endpoint>();
    visitor.visit::<cache_path_delete::Endpoint>();
    visitor.visit::<cache_path_get::Endpoint>();
    visitor.visit::<cache_path_list::Endpoint>();
    visitor.visit::<cache_update::Endpoint>();
    visitor.visit::<ci_binding_delete::Endpoint>();
    visitor.visit::<ci_binding_update::Endpoint>();
    visitor.visit::<grant_delete::Endpoint>();
    visitor.visit::<grant_update::Endpoint>();
    visitor.visit::<invoice_pay::Endpoint>();
    visitor.visit::<invoice_pdf_get::Endpoint>();
    visitor.visit::<payment_method_delete::Endpoint>();
    visitor.visit::<plan_list::Endpoint>();
    visitor.visit::<robot_ci_binding_create::Endpoint>();
    visitor.visit::<robot_ci_binding_list::Endpoint>();
    visitor.visit::<robot_delete::Endpoint>();
    visitor.visit::<robot_get::Endpoint>();
    visitor.visit::<robot_grant_list::Endpoint>();
    visitor.visit::<robot_token_create::Endpoint>();
    visitor.visit::<robot_token_delete::Endpoint>();
    visitor.visit::<robot_token_list::Endpoint>();
    visitor.visit::<robot_update::Endpoint>();
    visitor.visit::<storage_size::Endpoint>();
    visitor.visit::<user_account_list::Endpoint>();
    visitor.visit::<user_delete::Endpoint>();
    visitor.visit::<user_get::Endpoint>();
    visitor.visit::<user_grant_list::Endpoint>();
    visitor.visit::<user_session_current_delete::Endpoint>();
    visitor.visit::<user_session_delete::Endpoint>();
    visitor.visit::<user_session_list::Endpoint>();
    visitor.visit::<user_token_create::Endpoint>();
    visitor.visit::<user_token_delete::Endpoint>();
    visitor.visit::<user_token_list::Endpoint>();
    visitor.visit::<user_token_update::Endpoint>();
}
