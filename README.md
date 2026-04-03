# Wistfare Rust SDK

The official Rust SDK for the [Wistfare Serverless GPU Platform](https://wistfare.com).

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
wistfare = "0.1"
```

## Quick Start

```rust
use wistfare::{Client, Config};

#[tokio::main]
async fn main() -> Result<(), wistfare::Error> {
    let client = Client::new(Config::from_env()?);

    let result = client
        .invoke("predict", serde_json::json!({ "prompt": "Hello, world!" }))
        .await?;

    println!("Result: {}", result);
    Ok(())
}
```

## Features

- **Async-first**: Built on `tokio` and `reqwest`
- **Type-safe**: Strongly typed configuration and responses
- **Image Builder**: Define container environments programmatically
- **Error Handling**: Rich error types with `thiserror`
- **Runner**: Embedded HTTP server for function execution via `axum`

## Documentation

See the [Getting Started Guide](https://github.com/Wistfare/cloud/blob/main/docs/serverless-gpu/getting-started.md).

## License

MIT
