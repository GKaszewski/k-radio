use auth::RandomLinkSecret;
use domain::ports::LinkSecretPort;

#[test]
fn secrets_are_long_random_and_safe_in_a_url() {
    let (first, second) = (RandomLinkSecret.generate(), RandomLinkSecret.generate());
    assert_ne!(first, second);
    assert_eq!(first.len(), 43);
    assert!(
        first
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    );
}

#[test]
fn a_digest_is_stable_and_does_not_show_the_secret() {
    let digest = RandomLinkSecret.digest("secret");
    assert_eq!(digest, RandomLinkSecret.digest("secret"));
    assert_ne!(digest, RandomLinkSecret.digest("Secret"));
    assert!(!digest.value().contains("secret"));
}
