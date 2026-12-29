use auth::Argon2PasswordHasher;
use domain::ports::PasswordHasherPort;
use domain::user::PasswordHash;

#[test]
fn a_password_hashed_by_an_older_release_still_works() {
    let stored = PasswordHash::new(
        "$argon2id$v=19$m=19456,t=2,p=1$EHq12VjU9qpMUD+Vr7cr6w$/WCatQzTK4FlQzeIGDbOn8xGNQGi1FnRqsuwYSKYTwg".into(),
    );
    assert!(Argon2PasswordHasher.verify("long enough", &stored).unwrap());
    assert!(
        !Argon2PasswordHasher
            .verify("wrong enough", &stored)
            .unwrap()
    );
}
