pub mod handlers;
pub mod models;
pub mod state;

use axum::{
    routing::{get, post},
    Router,
};

use state::SharedState;

/// Build the CRM application. Tests and the binary share the same router.
pub fn app(state: SharedState) -> Router {
    Router::new()
        .route("/", get(handlers::dashboard))
        .route("/search", get(handlers::search))
        .route(
            "/accounts",
            get(handlers::accounts_list).post(handlers::account_create),
        )
        .route("/accounts/search", get(handlers::accounts_search))
        .route("/accounts/new", get(handlers::account_new))
        .route("/accounts/:id", get(handlers::account_detail))
        .route("/accounts/:id/edit", get(handlers::account_edit))
        .route("/accounts/:id/update", post(handlers::account_update))
        .route("/accounts/:id/tab", get(handlers::account_tab))
        .route(
            "/tickets",
            get(handlers::tickets_list).post(handlers::ticket_create),
        )
        .route("/tickets/new", get(handlers::ticket_new))
        .route("/tickets/:id", get(handlers::ticket_detail))
        .route("/tickets/:id/edit", get(handlers::ticket_edit))
        .route("/tickets/:id/update", post(handlers::ticket_update))
        .route("/tickets/:id/tab", get(handlers::ticket_tab))
        .route("/tickets/:id/comments", post(handlers::ticket_comment))
        .route("/tickets/:id/status", post(handlers::ticket_status))
        .with_state(state)
}
