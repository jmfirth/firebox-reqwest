#![cfg(not(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none"))))]
#![cfg(not(feature = "rustls-tls-manual-roots-no-provider"))]
mod support;
use support::server;

#[tokio::test]
#[should_panic(expected = "test server should not panic")]
async fn server_panics_should_propagate() {
    let server = server::http(|_| async {
        panic!("kaboom");
    });

    let _ = reqwest::get(format!("http://{}/ci", server.addr())).await;
}
