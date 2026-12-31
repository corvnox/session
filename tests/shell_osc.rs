// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::percent::{decode_token, encode_path, encode_token};
use corvnox_session::shell::{
    PromptMark, osc_title, osc7, osc94, osc133, osc133_finished, percent_path, remote_attach_argv,
    remote_bootstrap_script, sanitize_host, sanitize_title, ssh_helper_source, validate_ssh_host,
};

fn payload(osc: &str) -> &str {
    osc.strip_prefix("\u{1b}]")
        .and_then(|rest| rest.strip_suffix('\u{7}'))
        .expect("osc envelope")
}

#[test]
fn percent_encoding_roundtrips_and_rejects_bad_tokens() {
    let token = encode_token(b"a b/\x1b\n%");
    assert_eq!(token, "a%20b%2F%1B%0A%25");
    assert_eq!(decode_token(&token, 64).unwrap(), "a b/\x1b\n%");
    assert!(decode_token("%zz", 64).is_err());
    assert!(decode_token("%4", 64).is_err());
    assert!(decode_token("abc", 2).is_err());
    assert_eq!(encode_path("a b/é"), "a%20b/%C3%A9");
}

#[test]
fn adversarial_cwd_is_percent_encoded_without_raw_controls() {
    let cwd = "/tmp/\x1b]0;evil\x07\n\r\u{202e}dir";
    let encoded = percent_path(cwd);
    assert!(encoded.starts_with('/'));
    assert!(!encoded.contains('\u{1b}'));
    assert!(!encoded.contains('\u{7}'));
    assert!(encoded.contains("%1B"));
    assert!(encoded.contains("%07"));
    let line = osc7("evil\x1bhost name", cwd);
    let inner = payload(&line);
    assert!(inner.starts_with("7;file://evilhostname/tmp/"));
    assert!(!inner.chars().any(|ch| ch.is_control()));
    assert_eq!(sanitize_host("bad host\x1b"), "badhost");
    assert_eq!(sanitize_host("\x1b\x07"), "localhost");
}

#[test]
fn title_and_mark_helpers_sanitize_and_validate() {
    let title = sanitize_title("ok\x1b\u{202e}title\u{2066}");
    assert!(!title.chars().any(|ch| ch.is_control()));
    assert!(!title.contains('\u{202e}'));
    assert!(sanitize_title(&"a".repeat(400)).chars().count() <= 256);
    assert!(!payload(&osc_title("x\x07y")).contains('\x07'));
    assert_eq!(osc133(PromptMark::PromptStart), "\u{1b}]133;A\u{7}");
    assert_eq!(osc133_finished(255).unwrap(), "\u{1b}]133;D;255\u{7}");
    assert!(osc133_finished(256).is_err());
    assert!(osc133_finished(-1).is_err());
    assert!(osc94(3, 100).is_ok());
    assert!(osc94(4, 0).is_err());
    assert!(osc94(0, 101).is_err());
}

#[test]
fn remote_bootstrap_validates_hosts_and_embeds_helper() {
    let script = remote_bootstrap_script("alice@example.org", "xterm-corvnox").unwrap();
    assert!(script.contains("TERM='xterm-corvnox'"));
    assert!(script.contains("ssh -t -- 'alice@example.org'"));
    assert!(remote_bootstrap_script("-oProxyCommand=bad", "corvnox").is_err());
    assert!(remote_bootstrap_script("bad host", "corvnox").is_err());
    assert!(remote_bootstrap_script("host", "bad-term").is_err());
    assert!(validate_ssh_host("host").is_ok());
    let argv = remote_attach_argv("host", "corvnox", Some("sh")).unwrap();
    assert!(argv.contains(&"SetEnv=TERM=corvnox".to_owned()));
    assert!(ssh_helper_source().contains("ssh-helper.sh"));
}
