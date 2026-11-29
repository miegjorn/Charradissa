use charradissa_core::config::resolve_default_agent_url as resolve;

#[test]
fn configured_value_wins_over_env() {
    assert_eq!(resolve(Some("http://a:1"), Some("http://b:2")).as_deref(), Some("http://a:1"));
}

#[test]
fn blank_configured_value_switches_the_relay_off_even_with_env() {
    assert_eq!(resolve(Some(""), Some("http://b:2")), None);
    assert_eq!(resolve(Some("  "), None), None);
}

#[test]
fn env_is_the_fallback_when_nothing_is_configured() {
    assert_eq!(resolve(None, Some(" http://b:2 ")).as_deref(), Some("http://b:2"));
}

#[test]
fn no_config_and_no_env_means_no_default() {
    assert_eq!(resolve(None, None), None);
    assert_eq!(resolve(None, Some("")), None);
}
