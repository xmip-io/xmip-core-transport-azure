#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    warn(
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing,
        reason = "reads bytes a Party sent: a length or offset that does not fit is refused, \
                  never a panic; a test indexes what it checked, and its panic is its failure"
    )
)]

//! What every Azure technology speaks over HTTP. Not a transport of its
//! own: azure-blob, azure-service-bus and azure-event-hubs ride on it, and
//! on the http technology beneath it.
//!
//! ```text
//! signing.rs     what Shared Key and the Shared Access Signature ask of a
//!                request, and the forms a Location's key goes out in: the
//!                signing itself the mechanisms' modules', a Location
//!                presenting and a far end admitting through the
//!                capability's traits
//! key_name.rs    the shared access policy a Location signs under, and its
//!                secret, for azure-service-bus and azure-event-hubs
//! namespace.rs   a servicebus.windows.net namespace, for azure-service-bus
//!                and azure-event-hubs: Xmip's side of one, each request
//!                signed for its entity and its answer judged, and what a
//!                far end standing in for one answers
//! ```
//!
//! The signature and the namespace's answers lived in the http technology
//! from 2026-09-14, when azure-event-hubs was found importing
//! azure-service-bus, and Shared Key in azure-blob. The owner ruled on
//! 2026-09-22 that what one vendor speaks leaves HTTP for a crate of that
//! vendor's: http keeps HTTP, and a technology riding on Azure depends on
//! this crate, never on a sibling (ADR-0044). The signatures left on
//! 2026-12-04 for their mechanisms' modules (ADR-0068). The call each of
//! azure-service-bus and azure-event-hubs made to its namespace came here
//! on 2026-12-10 (`namespace::Namespace`).
//!
//! Built with its `declaration` feature alone, the crate is the setting
//! azure-service-bus and azure-event-hubs declare, `key_name::key_name`: the
//! transport guide's "The declaration",
//! `module/core/capability/transport/doc/adding-a-transport.md`.

#[cfg(feature = "declaration")]
pub mod key_name;
#[cfg(feature = "default")]
pub mod namespace;
#[cfg(feature = "default")]
pub mod signing;
