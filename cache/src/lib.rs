//! The endpoints of `cache.sub60.dev`.

extern crate alloc;

pub mod missing_narinfos;
pub mod nar_get;
pub mod nar_head;
pub mod nar_multiparts;
pub mod nar_multiparts_complete;
pub mod nar_multiparts_parts;
pub mod nar_put;
pub mod narinfo_get;
pub mod narinfo_head;
pub mod narinfo_put;
pub mod nix_cache_info;

#[derive(Debug, Clone, PartialEq, Eq, sub60_endpoint::PathParams)]
#[route("/{account}/{cache}")]
pub struct CachePath {
    pub account: sub60_types::AccountName,
    pub cache: sub60_types::CacheName,
}

/// Calls the visitor on each of the cache's endpoints.
pub fn visit_endpoints<V: sub60_endpoint::EndpointVisitor>(visitor: &mut V) {
    visitor.visit::<missing_narinfos::Endpoint>();
    visitor.visit::<nar_get::Endpoint>();
    visitor.visit::<nar_head::Endpoint>();
    visitor.visit::<nar_multiparts::Endpoint>();
    visitor.visit::<nar_multiparts_complete::Endpoint>();
    visitor.visit::<nar_multiparts_parts::Endpoint>();
    visitor.visit::<nar_put::Endpoint>();
    visitor.visit::<narinfo_get::Endpoint>();
    visitor.visit::<narinfo_head::Endpoint>();
    visitor.visit::<narinfo_put::Endpoint>();
    visitor.visit::<nix_cache_info::Endpoint>();
}
