// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Christian Wöhrle and the Ferrosky contributors

use ferrosky_plugin::{Host, Plugin, Response};
use serde_json::{Value, json};

/// Kept apart from [`Host`], so that it can be tested without Ferrosky.
fn greeting_in(settings: &Value) -> String {
    settings["greeting"].as_str().unwrap_or_default().to_owned()
}

fn greeting(host: &Host) -> String {
    greeting_in(&host.settings())
}

#[tokio::main]
async fn main() -> Result<(), ferrosky_plugin::Error> {
    Plugin::new(env!("CARGO_PKG_VERSION"))
        .settings()
        .instruction("greet", |call| async move {
            let text = greeting(&call.host);
            call.progress(Some(1.0), text.as_str());
            Ok(json!({ "greeting": text }))
        })
        .route("/greeting", |request| async move {
            Response::json(&json!({ "text": greeting(&request.host) }))
        })
        .panel("main")
        .run()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_greeting_comes_from_the_settings() {
        assert_eq!(greeting_in(&json!({ "greeting": "Hello" })), "Hello");
        assert_eq!(greeting_in(&Value::Null), "");
    }
}
