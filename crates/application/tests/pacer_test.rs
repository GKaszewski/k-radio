use std::time::Duration;

use tokio::time::Instant;

use application::broadcast::Pacer;

#[tokio::test(start_paused = true)]
async fn runs_three_seconds_ahead_and_no_more() {
    let started = Instant::now();
    let mut pacer = Pacer::default();
    for _ in 0..100 {
        pacer.wait(17_640).await;
    }
    let taken = started.elapsed();
    assert!(
        taken >= Duration::from_millis(6_800) && taken <= Duration::from_secs(7),
        "{taken:?}"
    );
}
