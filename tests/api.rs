use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use axum_backend_temp::{build_router, config::AppConfig, state::AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn read_json(body: Body) -> Value {
    let bytes = body.collect().await.expect("leer cuerpo").to_bytes();
    serde_json::from_slice(&bytes).expect("JSON válido")
}

#[tokio::test]
async fn root_returns_service_metadata() {
    let app = build_router(AppState::new(AppConfig::default()));
    let res = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let request_id = res.headers().get("x-request-id");
    assert!(request_id.is_some());

    let json = read_json(res.into_body()).await;
    assert_eq!(json["status"], "running");
    assert_eq!(json["service"], "axum-backend-temp");
}

#[tokio::test]
async fn health_returns_ok_and_uptime() {
    let app = build_router(AppState::new(AppConfig::default()));
    let res = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .header("x-request-id", "custom-req-42")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get("x-request-id").unwrap(), "custom-req-42");

    let json = read_json(res.into_body()).await;
    assert_eq!(json["status"], "ok");
    assert!(json["uptime_secs"].is_number());
    assert!(json["version"].is_string());
}

#[tokio::test]
async fn ready_reflects_draining_state() {
    let state = AppState::new(AppConfig::default());
    let app = build_router(state.clone());

    let ok_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_res.status(), StatusCode::OK);
    assert_eq!(read_json(ok_res.into_body()).await["status"], "ready");

    state.set_ready(false);
    let draining_res = app
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(draining_res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        read_json(draining_res.into_body()).await["status"],
        "draining"
    );
}

#[tokio::test]
async fn api_v1_info_returns_env_and_version() {
    let cfg = AppConfig {
        app_env: "test".to_string(),
        ..AppConfig::default()
    };
    let app = build_router(AppState::new(cfg));
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/info")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let json = read_json(res.into_body()).await;
    assert_eq!(json["env"], "test");
    assert_eq!(json["service"], "axum-backend-temp");
}

#[tokio::test]
async fn unknown_route_returns_structured_404_json() {
    let app = build_router(AppState::new(AppConfig::default()));
    let res = app
        .oneshot(
            Request::builder()
                .uri("/no-existe")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let json = read_json(res.into_body()).await;
    assert_eq!(json["error"]["code"], "not_found");
    assert!(json["error"]["message"].is_string());
}
