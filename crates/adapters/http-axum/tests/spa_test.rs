use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_axum::spa::serve_spa;
use tower::util::ServiceExt;

async fn status_of(path: &str) -> StatusCode {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("index.html"), "page").unwrap();
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();

    serve_spa(folder.path().to_str().unwrap())
        .oneshot(request)
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn a_page_address_gets_the_page() {
    assert_eq!(status_of("/stations/new").await, StatusCode::OK);
}

#[tokio::test]
async fn an_address_too_long_for_a_file_name_is_not_found() {
    let path = format!("/{}", "a".repeat(300));
    assert_eq!(status_of(&path).await, StatusCode::NOT_FOUND);
    let deep = "/folder".repeat(1000);
    assert_eq!(status_of(&deep).await, StatusCode::NOT_FOUND);
}
