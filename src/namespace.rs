//! A `servicebus.windows.net` namespace, which Service Bus and Event Hubs
//! both answer at: Xmip's side of one ([`Namespace`]), and what a far end
//! standing in for one answers ([`error`], [`origin`]).
//!
//! A request goes to an entity under the namespace, a queue or a hub, with
//! the namespace's `Host`, signed for the entity's URL by the identity the
//! Location presents, over a connection kept to the namespace, and its
//! answer is judged. azure-service-bus and azure-event-hubs each wrote that
//! call in a client of their own until 2026-12-10; it is written here once.
//!
//! An error is an XML `Error` with a `Code` that repeats the status and a
//! `Detail` that says what went wrong, its leading subcode the part worth
//! reading — `40103` is a bad signature, `50002` a namespace that is busy.
//! Service Bus and Event Hubs answer the same shapes at the same
//! namespaces; azure-service-bus carried this for azure-event-hubs to take
//! until 2026-09-14, and the http technology from then until the owner's
//! ruling of 2026-09-22: what Azure answers is shared through the Azure
//! crate, never sideways (ADR-0044).

use std::fmt;
use std::time::Duration;

use codec::xml::escape;
use transport::Presenting;
use transport::error::{Result, fitting};

use http::endpoint::{Connections, Offer};
use http::signed::Signer;
use http::status;
use net::Endpoint;
use net::http::{Request, Response};

/// A service a namespace serves, as the technology speaking to it names
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Service {
    /// The technology its requests go out from, `azure-service-bus`: what
    /// the identity's presenter is told it signs for.
    pub technology: &'static str,
    /// The service a refusal is from, `Service Bus`, which the failure
    /// opens with: `Service Bus answered 401 40103: …`.
    pub name: &'static str,
}

/// Xmip's side of a namespace: its URL, the connections kept to it, and
/// the identity each request to one of its entities is signed by.
#[derive(Debug)]
pub struct Namespace {
    service: Service,
    /// The namespace's URL with no trailing `/`, which an entity's URL
    /// opens with.
    url: String,
    endpoint: Endpoint,
    signer: Signer,
    timeout: Option<Duration>,
    /// The connections kept to the service, shared with the transport
    /// that made this namespace.
    connections: Connections,
}

impl Namespace {
    /// Speak to `service` at the namespace at `endpoint` —
    /// `http://host:port` or `https://host:port` — as the shared access
    /// policy `policy`, each request signed by the identity `presenting`
    /// holds, its secret read as the request is made; unsigned where it is
    /// handed none. Its connections are kept among `connections`, which the
    /// transport holds across every client it makes, and an answer is waited
    /// for no longer than `timeout`, or as long as the connection lasts
    /// where it is `None`.
    ///
    /// # Errors
    /// Where `endpoint` is not an HTTP URL.
    pub fn new(
        service: Service,
        endpoint: &str,
        policy: &str,
        presenting: Option<Presenting>,
        (connections, timeout): (&Connections, Option<Duration>),
    ) -> Result<Self> {
        let parsed = Endpoint::parse(endpoint)?;
        Ok(Self {
            service,
            url: endpoint.trim_end_matches('/').to_string(),
            signer: Signer::new(presenting, policy, &parsed, service.technology),
            endpoint: parsed,
            timeout,
            connections: connections.clone(),
        })
    }

    /// The resource a token for `entity`, a queue or a hub, names: the
    /// entity's own URL.
    #[must_use]
    pub fn resource(&self, entity: &str) -> String {
        format!("{}/{entity}", self.url)
    }

    /// The namespace's answer to `request`, which is for `entity`: sent with
    /// the namespace's `Host`, signed for the entity's URL, over a
    /// connection kept to the namespace; a 2xx answer as it is.
    ///
    /// # Errors
    /// Where the identity's presenter refused, or the namespace could not
    /// be reached or answered anything but 2xx: a failure naming the status
    /// and the detail the namespace put in the body, retryable where it says
    /// come back — a server fault, a timeout, a throttle, a namespace that is
    /// busy.
    pub fn call(&self, entity: &str, request: Request) -> Result<Response> {
        let request = request.header(codec::header::HOST, &self.endpoint.authority());
        let length = fitting(request.body.len(), "a body whose length is past 64 bits")?;
        let signed = self.signer.sign(&self.resource(entity), request, length)?;
        let answer =
            self.connections
                .exchange(&self.endpoint, self.timeout, Offer::Http11, &signed)?;
        judge(self.service.name, answer)
    }
}

/// The far end's answer that is not a result: an `Error` with `status` for
/// its code and `detail` for what went wrong, `40103: Invalid authorization
/// token signature` style.
#[must_use]
pub fn error(status: u16, detail: &str) -> Response {
    let body = format!(
        "<Error><Code>{status}</Code><Detail>{}</Detail></Error>",
        escape(detail)
    );
    Response {
        body: body.into_bytes(),
        ..Response::new(status).header(
            codec::header::CONTENT_TYPE,
            "application/xml; charset=utf-8",
        )
    }
}

/// The subcode an error's detail opens with — `40103` — or the whole detail
/// where it opens with none.
#[must_use]
pub fn subcode(detail: &str) -> String {
    detail
        .split_once(':')
        .map_or(detail, |(code, _)| code)
        .trim()
        .to_string()
}

/// `entity`, a queue or a hub, as a far end standing in for the namespace
/// names it in an origin: at the namespace the request's `Host` reaches,
/// then the entity's path, `http://ns.local/orders`.
#[must_use]
pub fn origin(request: &Request, entity: &str) -> impl fmt::Display {
    let host = request
        .header_value(codec::header::HOST)
        .unwrap_or_default();
    fmt::from_fn(move |f| write!(f, "http://{host}/{entity}"))
}

/// A 2xx answer as it is; anything else as a failure from `service` naming
/// the status and the detail the namespace put in the body, retryable where
/// it says come back.
fn judge(service: &str, response: Response) -> Result<Response> {
    status::judge(
        service,
        response,
        |answer| {
            answer
                .text()
                .ok()
                .and_then(|xml| codec::xml::text(xml, "Detail").ok().flatten())
                .unwrap_or_default()
        },
        |detail| detail.starts_with("50002"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn a_server_failure_is_worth_repeating_and_a_client_one_is_not() {
        assert!(
            judge("Service Bus", Response::new(503))
                .expect_err("s")
                .retryable
        );
        assert!(
            judge("Service Bus", Response::new(429))
                .expect_err("t")
                .retryable
        );
        let busy = error(500, "50002: The server is busy <now>");
        assert_eq!(
            busy.header_value(codec::header::CONTENT_TYPE),
            Some("application/xml; charset=utf-8")
        );
        assert!(busy.text().expect("text").contains("busy &lt;now&gt;"));
        assert!(judge("Service Bus", busy).expect_err("busy").retryable);
        let denied = judge(
            "Event Hubs",
            error(401, "40103: Invalid authorization token signature"),
        )
        .expect_err("denied");
        assert!(!denied.retryable);
        assert_eq!(
            denied.message,
            "Event Hubs answered 401 40103: Invalid authorization token signature"
        );
        assert_eq!(subcode("40103: Invalid"), "40103");
        assert_eq!(subcode("no such entity"), "no such entity");
        assert_eq!(judge("x", Response::new(204)).expect("ok").status, 204);
    }

    #[test]
    fn an_entity_is_named_under_the_namespace_and_one_nobody_answers_is_worth_repeating() {
        const BUS: Service = Service {
            technology: "azure-service-bus",
            name: "Service Bus",
        };
        let nobody = Namespace::new(
            BUS,
            "http://127.0.0.1:1/",
            "policy",
            None,
            (&Connections::new(), None),
        )
        .expect("a URL");
        assert_eq!(nobody.resource("orders"), "http://127.0.0.1:1/orders");
        let request = Request::new("POST", "/orders/messages");
        assert!(
            nobody
                .call("orders", request)
                .expect_err("nobody")
                .retryable
        );
        assert_matches!(
            Namespace::new(BUS, "ns.local", "policy", None, (&Connections::new(), None)),
            Err(_)
        );
        let taken =
            Request::new("POST", "/orders/messages").header(codec::header::HOST, "ns.local");
        assert_eq!(
            origin(&taken, "orders").to_string(),
            "http://ns.local/orders"
        );
    }
}
