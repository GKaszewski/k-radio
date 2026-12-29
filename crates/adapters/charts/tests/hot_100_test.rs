use std::time::{Duration, SystemTime};

use axum::Router;
use axum::routing::get;

use charts::Hot100Chart;
use domain::chart::ChartMonth;
use domain::ports::ChartPort;

const ARCHIVE: &str = r#"[
  {"date":"1991-06-01","data":[
    {"song":"Losing My Religion","artist":"R.E.M.","this_week":9,"last_week":null,"peak_position":9,"weeks_on_chart":3}]},
  {"date":"1991-06-22","data":[
    {"song":"Losing My Religion","artist":"R.E.M.","this_week":4,"last_week":5,"peak_position":null,"weeks_on_chart":6}]},
  {"date":"1991-08-03","data":[
    {"song":"Losing My Religion","artist":"R.E.M.","this_week":30,"last_week":22,"peak_position":4,"weeks_on_chart":12}]}]"#;

async fn serve() -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/all.json", listener.local_addr().unwrap());
    let router = Router::new().route("/all.json", get(|| async { ARCHIVE }));
    (
        url,
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() }),
    )
}

#[tokio::test]
async fn keeps_the_best_position_and_works_from_the_saved_copy() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("chart.json");
    let (url, server) = serve().await;
    let entries = Hot100Chart::new(url, file.clone())
        .unwrap()
        .entries()
        .await
        .unwrap();
    let month = |text| ChartMonth::parse(text).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].best_by_month,
        [(month("1991-06"), 4), (month("1991-08"), 30)]
    );
    server.abort();

    let offline = Hot100Chart::new("http://127.0.0.1:9/gone".into(), file.clone()).unwrap();
    assert_eq!(offline.entries().await.unwrap(), entries);
    let last_week = SystemTime::now() - Duration::from_secs(7 * 24 * 60 * 60);
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(last_week)
        .unwrap();
    assert_eq!(offline.entries().await.unwrap(), entries);
}

#[tokio::test]
async fn without_any_copy_an_outage_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let chart =
        Hot100Chart::new("http://127.0.0.1:9/gone".into(), folder.path().join("c")).unwrap();
    assert!(chart.entries().await.is_err());
}

#[tokio::test]
async fn a_copy_saved_by_an_older_version_is_downloaded_again() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("chart.json");
    std::fs::write(&file, r#"[["Losing My Religion","R.E.M.",4]]"#).unwrap();
    let (url, _server) = serve().await;
    let entries = Hot100Chart::new(url, file)
        .unwrap()
        .entries()
        .await
        .unwrap();
    assert_eq!(entries[0].best_by_month.len(), 2);
}
