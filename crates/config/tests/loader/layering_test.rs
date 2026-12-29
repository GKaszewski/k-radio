use figment::Jail;

use config::load;

#[test]
fn with_nothing_set_the_defaults_stand() {
    Jail::expect_with(|_| {
        let loaded = load().unwrap();
        assert_eq!(loaded.server.port, 3000);
        assert!(!loaded.auth.allow_registration);
        assert!(!loaded.chart.enabled);
        assert!(!loaded.server.cors.allow_any_origin);
        Ok(())
    });
}

#[test]
fn the_environment_beats_the_file_and_the_file_beats_the_defaults() {
    Jail::expect_with(|jail| {
        jail.create_file("config.toml", "[server]\nport = 4000\nhost = \"127.0.0.1\"")?;
        jail.set_env("KRADIO_SERVER__PORT", "5000");
        jail.set_env("KRADIO_AUTH__JWT_SECRET", "from-the-environment");
        let loaded = load().unwrap();
        assert_eq!(
            (loaded.server.port, loaded.server.host.as_str()),
            (5000, "127.0.0.1")
        );
        assert_eq!(
            loaded.auth.jwt_secret.as_deref(),
            Some("from-the-environment")
        );
        Ok(())
    });
}
