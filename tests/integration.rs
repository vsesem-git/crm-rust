use axum::{
    body::Body,
    response::Response,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

use crm_rust::{
    app,
    state::{shared_state, AppState},
};

fn test_app() -> Router {
    app(shared_state())
}

async fn get(app: &Router, uri: &str) -> Response {
    app.clone()
        .oneshot(
            axum::http::Request::builder()
                .method("GET")
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn post(app: &Router, uri: &str, form: &str) -> Response {
    app.clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", "application/x-www-form-urlencoded")
                .header("hx-request", "true")
                .body(Body::from(form.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn response_body(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn seed_contains_ten_accounts_and_fifteen_tickets() {
    let state = AppState::seed();
    assert_eq!(state.accounts.len(), 10);
    assert_eq!(state.tickets.len(), 15);
    assert!(!state.comments.is_empty());
    assert!(state.tickets.iter().all(|ticket| state.account(ticket.account_id).is_some()));
}

#[tokio::test]
async fn main_pages_render() {
    let app = test_app();
    for uri in [
        "/",
        "/accounts",
        "/tickets",
        "/accounts/1",
        "/accounts/1?tab=details",
        "/accounts/1/tab?tab=tickets",
        "/accounts/new",
        "/accounts/1/edit",
        "/tickets/1",
        "/tickets/1?tab=details",
        "/tickets/1/tab?tab=summary",
        "/tickets/new",
        "/tickets/1/edit",
        "/search?q=test",
    ] {
        let response = get(&app, uri).await;
        assert_eq!(response.status(), axum::http::StatusCode::OK, "GET {uri} did not render");
    }
}

#[tokio::test]
async fn creates_an_account() {
    let app = test_app();
    let response = post(
        &app,
        "/accounts",
        "name=Integration+Company&inn=1234567890&phone=%2B7+999+000-00-00&city=Moscow",
    )
    .await;
    assert!(response.status().is_redirection());
    let location = response.headers()["location"].to_str().unwrap().to_string();
    let detail = get(&app, &location).await;
    assert_eq!(detail.status(), axum::http::StatusCode::OK);
    assert!(response_body(detail).await.contains("Integration Company"));
}

#[tokio::test]
async fn creates_a_ticket() {
    let app = test_app();
    let response = post(
        &app,
        "/tickets",
        "account_id=1&subject=Integration+ticket&description=Test+description",
    )
    .await;
    assert!(response.status().is_redirection());
    let location = response.headers()["location"].to_str().unwrap().to_string();
    let detail = get(&app, &location).await;
    assert_eq!(detail.status(), axum::http::StatusCode::OK);
    let body = response_body(detail).await;
    assert!(body.contains("Integration ticket"));
    assert!(body.contains("TT-016"));
}

#[tokio::test]
async fn adds_a_comment() {
    let app = test_app();
    let response = post(&app, "/tickets/1/comments", "body=Hello+from+integration+test").await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let fragment = response_body(response).await;
    assert!(fragment.contains("Hello from integration test"));
    assert!(fragment.contains("Анна Соколова"));

    let detail = get(&app, "/tickets/1").await;
    assert!(response_body(detail).await.contains("Hello from integration test"));
}

#[tokio::test]
async fn changes_ticket_status() {
    let app = test_app();
    let response = post(&app, "/tickets/1/status", "status=%D0%97%D0%B0%D0%BA%D1%80%D1%8B%D1%82%D0%B0").await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    assert!(response_body(response).await.contains("Закрыта"));
    let detail = get(&app, "/tickets/1").await;
    assert!(response_body(detail).await.contains("badge-closed"));
}
