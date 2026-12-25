use std::net::SocketAddr;

use crm_rust::{app, state::shared_state};

#[tokio::main]
async fn main() {
    let state = shared_state();
    let application = app(state);
    let address = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind CRM server to 0.0.0.0:3000");
    println!("CRM demo is ready on http://0.0.0.0:3000");
    println!("Open http://<container-ip>:3000 from the host machine");
    axum::serve(listener, application)
        .await
        .expect("CRM server stopped unexpectedly");
}
