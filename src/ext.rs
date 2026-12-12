//! Extensions for HTTP messages in netty.
//!
//! Extensions carry metadata and callbacks alongside a message's headers and body.
//! Use [`http::Request::extensions`] or [`http::Response::extensions`] to read the
//! message's [`http::Extensions`] map.
//!
//! This module provides:
//!
//! - [`ReasonPhrase`]: a non-canonical reason phrase received in an HTTP/1 response.
//! - [`on_informational`]: a callback for HTTP/1 informational responses, excluding 101.
//! - [`on_preserve_header`]: custom request header handling, including HTTP/1 casing and order.
//!
//! For example, a response may carry a reason phrase:
//!
//! ```
//! # let response = http::Response::new(());
//! let reason = response.extensions().get::<netty::ext::ReasonPhrase>();
//! if let Some(reason) = reason {
//!     println!("{reason:?}");
//! }
//! ```

mod expect_continue;
mod h1_reason_phrase;
mod host_as_authority;
mod informational;
mod no_implied_content_length;
mod on_taken;
mod preserve_header;
mod raw_chunks;
mod raw_headers;
mod raw_request;
#[cfg(feature = "http2")]
mod server_push;

#[cfg(feature = "http2")]
pub use self::server_push::{PushedResponse, ServerPush};
pub use self::{
    expect_continue::{ExpectContinue, ReadClosed},
    h1_reason_phrase::ReasonPhrase,
    host_as_authority::HostAsAuthority,
    informational::on_informational,
    no_implied_content_length::NoImpliedContentLength,
    on_taken::OnTaken,
    preserve_header::{OnPreserveHeaderCallback, on_preserve_header},
    raw_chunks::{RawChunks, record_response_chunks},
    raw_headers::{RawHeaders, RawTrailers, TrailerSpacing},
    raw_request::{FieldSpacing, RawRequestTarget},
};
pub(crate) use self::{
    informational::OnInformational, preserve_header::OnPreserveHeader,
    raw_chunks::RecordResponseChunks,
};
