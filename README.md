# xmip-core-transport-azure

What every Azure technology speaks over HTTP: what Shared Key and the Shared Access Signature ask of a request, and a `servicebus.windows.net` namespace, each request to it signed and its answer judged, and what it answers when it refuses. Not a transport of its own:
[azure-blob](https://github.com/xmip-io/xmip-core-transport-azure-blob),
[azure-service-bus](https://github.com/xmip-io/xmip-core-transport-azure-service-bus)
and
[azure-event-hubs](https://github.com/xmip-io/xmip-core-transport-azure-event-hubs)
ride on it, and it rides on
[xmip-core-transport-http](https://github.com/xmip-io/xmip-core-transport-http).
Azure's own words live here, in neither http nor a sibling technology (ADR-0044, amendment 2026-09-24).
A technology of
[xmip-core-transport](https://github.com/xmip-io/xmip-core-transport).

| module | what |
| --- | --- |
| `signing` | what a Shared Key request carries before it is signed, `x-ms-date` (RFC 1123, written by `net::http::date`) and `x-ms-version` (`signing::dated`); where an identity goes out, `signing::FRAMES`, an `Authorization` header; and the form a Location's own key goes out in, `signing::SHARED_KEY` for azure-blob and `signing::SAS`, a Shared Access Signature, for azure-service-bus and azure-event-hubs; and what a far end asks before it serves a request, `signing::refusing`, for all three |
| `key_name` | the `key_name` setting, the shared access policy a Location signs under, for azure-service-bus and azure-event-hubs, `ROOT_POLICY`, the one a namespace is made with, which their loopback pairs sign under, and `signing_as`, which refuses a Location naming a secret and no policy as the node starts |
| `namespace` | for the same two: Xmip's side of a namespace, `namespace::Namespace`, which sends each request to a queue or a hub with the namespace's `Host`, signed for the entity's URL (`http::signed::Signer`), over the connections kept to it (`http::endpoint::Connections`), and judges the answer; and, for a far end standing in for one, a refusal, its subcode and an entity's origin |

## Signing

This crate signs and checks nothing. Each signature is made and checked by its mechanism's module, [xmip-core-authenticate-azure-shared-key](https://github.com/xmip-io/xmip-core-authenticate-azure-shared-key) for Shared Key and [xmip-core-authenticate-azure-sas](https://github.com/xmip-io/xmip-core-authenticate-azure-sas) for a Shared Access Signature, which the service links with the technologies that use them: a Location presents through `http::signed::Signer`, and a far end admits a request it took, or answers the words it was refused in, through `signing::refusing`, over `http::signed::admitted` (ADR-0068, amendment 2026-12-04; the owner, 2026-12-04: *Each authentication should be in its module aka repo*). A token's resource and fields are read where the token is checked, in xmip-core-authenticate-azure-sas. Each technology's README says what its Locations present.

## The declaration

The setting azure-service-bus and azure-event-hubs declare, `key_name`, is here, `key_name::KEY_NAME` and `key_name::key_name` (ADR-0064, amendment 2026-11-26), which their declarations take, each on the side it reads it. The `declaration` feature alone builds that setting, and `key_name::ROOT_POLICY` beside it, and no more, as the capability's guide says: [The declaration](https://github.com/xmip-io/xmip-core-transport/blob/main/doc/adding-a-transport.md#the-declaration).

| setting | side | default | what it sets |
| --- | --- | --- | --- |
| `key_name` | the declaring technology's | optional | the shared access policy a Shared Access Signature is made under |

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
