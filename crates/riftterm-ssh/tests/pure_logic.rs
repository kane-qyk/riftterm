//! Pure-logic unit tests for the SSH crate: configuration validation,
//! host-key policy decisions, the connection state machine, and secret-safe
//! debugging. These exercise no russh I/O, so they run deterministically.

use riftterm_ssh::{
    AuthConfig, ConnectionState, HostKeyPolicy, PolicyDecision, SshError, SshSessionConfig,
    known_hosts_policy, trust_on_first_use,
};

#[test]
fn valid_password_config_passes_validation() {
    let cfg = SshSessionConfig::new(
        "example.com",
        "alice",
        AuthConfig::Password {
            username: "alice".into(),
            password: "hunter2".into(),
        },
        known_hosts_policy("/tmp/known_hosts"),
    );
    assert!(cfg.validate().is_ok());
}

#[test]
fn validate_rejects_empty_host() {
    let cfg = SshSessionConfig::new(
        "   ",
        "bob",
        AuthConfig::Password {
            username: "bob".into(),
            password: "pw".into(),
        },
        HostKeyPolicy::RejectUnknown,
    );
    let err = cfg.validate().unwrap_err();
    assert!(matches!(err, SshError::Config(_)));
}

#[test]
fn valid_port_65535_accepted_and_0_rejected() {
    let ok = SshSessionConfig {
        host: "h".into(),
        port: 65535,
        username: "u".into(),
        auth: AuthConfig::Password {
            username: "u".into(),
            password: "p".into(),
        },
        policy: HostKeyPolicy::RejectUnknown,
    };
    assert!(ok.validate().is_ok());

    let zero = SshSessionConfig {
        port: 0,
        ..ok
    };
    assert!(matches!(zero.validate(), Err(SshError::Config(_))));
}

#[test]
fn address_formats_host_and_port() {
    let cfg = SshSessionConfig::new(
        "example.com",
        "alice",
        AuthConfig::Password {
            username: "alice".into(),
            password: "pw".into(),
        },
        HostKeyPolicy::RejectUnknown,
    );
    assert_eq!(cfg.address(), "example.com:22");
    assert_eq!(cfg.port, 22);
}

#[test]
fn pinned_policy_accepts_matching_fingerprint() {
    let policy = HostKeyPolicy::Pinned {
        host: "h".into(),
        fingerprint: "SHA256:abcd".into(),
    };
    assert_eq!(
        policy.decide(&"SHA256:abcd".to_string()),
        PolicyDecision::Accept,
        "a matching fingerprint must be accepted"
    );
    assert_eq!(
        policy.decide(&"SHA256:other".to_string()),
        PolicyDecision::Reject,
        "a different fingerprint must be rejected"
    );
}

#[test]
fn reject_unknown_always_rejects() {
    let policy = HostKeyPolicy::RejectUnknown;
    assert_eq!(policy.decide(&"any-fp".to_string()), PolicyDecision::Reject);
}

#[test]
fn records_on_first_use_only_for_trust_on_first_use() {
    assert!(trust_on_first_use("/tmp/kh").records_on_first_use());
    assert!(!known_hosts_policy("/tmp/kh").records_on_first_use());
    assert!(!HostKeyPolicy::RejectUnknown.records_on_first_use());
    assert!(!HostKeyPolicy::Pinned {
        host: "h".into(),
        fingerprint: "fp".into()
    }
    .records_on_first_use());
}

#[test]
fn connection_state_defaults_to_connecting() {
    assert_eq!(ConnectionState::default(), ConnectionState::Connecting);
    assert_ne!(ConnectionState::Ready, ConnectionState::Closed);
    // The closed state distinguishes clean shutdown from a failure.
    match ConnectionState::Failed("boom".into()) {
        ConnectionState::Failed(reason) => assert_eq!(reason, "boom"),
        other => panic!("unexpected variant: {other:?}"),
    }
}

#[test]
fn auth_presents_username() {
    let pw = AuthConfig::Password {
        username: "alice".into(),
        password: "pw".into(),
    };
    assert_eq!(pw.username(), "alice");

    let key = AuthConfig::PublicKey {
        key_path: "~/.ssh/id_ed25519".into(),
        passphrase: None,
    };
    // Public-key auth carries no username here; the config supplies it.
    assert_eq!(key.username(), "");
}

#[test]
fn auth_debug_redacts_password_secret() {
    let pw = AuthConfig::Password {
        username: "alice".into(),
        password: "s3cret-pass".into(),
    };
    let rendered = format!("{pw:?}");
    assert!(rendered.contains("alice"), "username should be shown: {rendered}");
    assert!(rendered.contains("<redacted>"), "must redact secret: {rendered}");
    assert!(!rendered.contains("s3cret-pass"), "must not leak secret: {rendered}");
}

#[test]
fn auth_debug_redacts_passphrase_but_shows_none_when_absent() {
    let with_pass = AuthConfig::PublicKey {
        key_path: "/keys/id_ed25519".into(),
        passphrase: Some("mypass".into()),
    };
    let rendered = format!("{with_pass:?}");
    assert!(rendered.contains("<redacted>"));
    assert!(!rendered.contains("mypass"), "must not leak passphrase: {rendered}");
    assert!(rendered.contains("/keys/id_ed25519"));

    let without = AuthConfig::PublicKey {
        key_path: "/keys/id_ed25519".into(),
        passphrase: None,
    };
    let rendered2 = format!("{without:?}");
    assert!(rendered2.contains("None"), "absent passphrase shows None: {rendered2}");
}

#[test]
fn auth_display_names_method() {
    assert_eq!(format!("{}", AuthConfig::Password { username: "u".into(), password: "p".into() }), "password");
    assert_eq!(
        format!(
            "{}",
            AuthConfig::PublicKey {
                key_path: "/k".into(),
                passphrase: None
            }
        ),
        "publickey"
    );
}

#[test]
fn validate_rejects_empty_public_key_path() {
    let cfg = SshSessionConfig {
        host: "h".into(),
        port: 22,
        username: "u".into(),
        auth: AuthConfig::PublicKey {
            key_path: std::path::PathBuf::new(),
            passphrase: None,
        },
        policy: HostKeyPolicy::RejectUnknown,
    };
    assert!(matches!(cfg.validate(), Err(SshError::Config(_))));
}
