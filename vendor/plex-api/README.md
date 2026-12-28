# plex-api

A typed Rust client for the Plex Media Server API. Needs Rust 1.88 or newer.

## Install

```sh
cargo add plex-api
cargo add tokio --features full
```

## First request

Set `PLEX_TOKEN` to your token and `API_SERVER` to the server's address. This program calls `GET /library/sections/all` (Get library sections (main Media Provider Only)) and prints the answer:

```rust
use plex_api::{Client, ClientOptions, ClientParameters};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?.with_options(ClientOptions {
        server_url: Some(std::env::var("API_SERVER")?),
        parameters: ClientParameters { client_identifier: Some("abc123".into()), ..Default::default() },
        ..Default::default()
    });
    let response = client.get_sections_default().await?;
    println!("{:#?}", response.data);
    Ok(())
}
```

Clone the client to use it in several tasks; the clones share its connections.

## Client parameters

Set these once. The client sends each one with the operations that declare it, so no operation takes them as input:

```rust
let client = Client::with_reqwest(credentials)?.with_options(ClientOptions {
    parameters: ClientParameters { client_identifier: Some("abc123".into()), ..Default::default() },
    ..Default::default()
});
```

| Name | What it is |
| --- | --- |
| `client_identifier` | An opaque identifier unique to the client. Sent as the header X-Plex-Client-Identifier with 322 operations, which need it. Example: abc123 |
| `device` | A relatively friendly name for the client device. Sent as the header X-Plex-Device with 321 operations, which work without it. Example: Roku 3 |
| `device_name` | A friendly name for the client. Sent as the header X-Plex-Device-Name with 321 operations, which work without it. Example: Living Room TV |
| `device_vendor` | The device vendor. Sent as the header X-Plex-Device-Vendor with 321 operations, which work without it. Example: Roku |
| `marketplace` | The marketplace on which the client application is distributed. Sent as the header X-Plex-Marketplace with 321 operations, which work without it. Example: googlePlay |
| `model` | A potentially less friendly identifier for the device model. Sent as the header X-Plex-Model with 321 operations, which work without it. Example: 4200X |
| `platform` | The platform of the client. Sent as the header X-Plex-Platform with 321 operations, which work without it. Example: Roku |
| `platform_version` | The version of the platform. Sent as the header X-Plex-Platform-Version with 321 operations, which work without it. Example: 4.3 build 1057 |
| `product` | The name of the client product. Sent as the header X-Plex-Product with 321 operations, which work without it. Example: Plex for Roku |
| `version` | The version of the client application. Sent as the header X-Plex-Version with 321 operations, which work without it. Example: 2.4.1 |

A call that needs a parameter you didn't set fails before it is sent. For other values, create another client.

## Credentials

`Client::from_env()` reads these variables once, when it creates the client:

| Variable | What it is |
| --- | --- |
| `PLEX_TOKEN` | The key that is sent as the header `X-Plex-Token` |

To pass credentials yourself, give `Credentials` to `Client::with_reqwest`; it has a constructor for each one that the API declares. The environment isn't read then.

A call that needs a credential you didn't supply fails before it is sent. The client doesn't fetch or refresh tokens.

## When a call fails

The server answered with an error that the API describes: that is the `Api` case of the operation's error, such as `GetServerInfoError::Api`, with the status and the decoded body. Anything else that goes wrong is its `Sdk` case, such as `GetServerInfoError::Sdk`: the connection failed, the call took too long, the input isn't valid, or the answer doesn't match the API description.

```rust
match client.get_sections_default().await {
    Ok(response) => println!("{:#?}", response.data),
    // The status is there when the server answered.
    Err(error) => match error.status() {
        Some(status) => eprintln!("HTTP {status}"),
        None => eprintln!("{error}"),
    },
}
```

The message names the operation, the place and the reason. It never holds a value that was sent or received, so it is safe to log.

## How calls behave

- Required inputs are arguments of `new`; optional ones have a `with_…` method each, and one that you leave out isn't sent.
- When an operation can succeed in only one way, `response.data` is the answer; otherwise match on the response.
- `ClientOptions` selects a server from the API description, or replaces it with `server_url`.
- Drop the future of a call, or the stream it returned, to cancel it.
- An event stream is an `ItemStream`; `next().await` gives the items one after the other.
- Requests, responses and stream items have size limits. Client options can lower them.
- Features: `reqwest-rustls` (default) is the client with reqwest and rustls, `http` the client with a transport of your own, and `serde-json` adds serde to the models. `default-features = false` leaves the models, validation and exact JSON, without any dependency.

## Timeouts and retries

A call may take 30 seconds, with its retries and the whole body. `ClientOptions::timeout` replaces this.

A failed call is sent again when that is safe and likely to help: the connection failed, or the server answered with 408, 429, 500, 502, 503 or 504. Safe calls are those that do the same when they arrive twice: `GET`, `HEAD`, `OPTIONS`, `TRACE`, `PUT`, `DELETE` and `QUERY`, but not `POST` and `PATCH`. In this API these are never repeated: `acceptInvite`, `addPlaylistItems`, `addToPlayQueue`, `applyUpdates`, `linkOAuthPin`, `markPlayed`, `mergeItems`, `shuffle`, `splitItem`, `writeMessage`.

A call is repeated up to 2 times. Set `ClientOptions::max_retries` to change that, up to 10; 0 turns it off. The wait before each repetition grows from half a second to 8 seconds and is partly random. When the server sends `Retry-After`, that decides. If it asks for more than a minute, the call ends with the server's answer. A call that timed out, or whose response had started to arrive, isn't repeated.

## Find an operation

[API.md](API.md) lists all 361 operations with the method that calls it, one line each, so you can search it by name, path or description.

## Reference

- `cargo doc --open --no-deps --all-features` builds the full reference, and docs.rs shows it
- [Operations](docs/operations.md), by tag
- [How calls behave](docs/execution-contract.md) in detail: transports, credentials, parameters, forms, streams and limits
- [Servers and validation](docs/policies.md)
- [Models](models.md) and [example values](examples.md)
