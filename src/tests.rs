use super::*;
#[test]
fn addresses_and_operators() {
    for (s, expected) in [
        ("localhost:8000/a", "http://localhost:8000/a"),
        ("[::1]:8080", "http://[::1]:8080/"),
        ("127.0.0.1", "http://127.0.0.1/"),
        ("example.org:9443/x", "https://example.org:9443/x"),
        ("example.org", "https://example.org/"),
        (
            "site:example.org rust",
            "https://www.google.com/search?q=site%3Aexample.org+rust",
        ),
    ] {
        assert_eq!(web::resolve(s, 0, true).as_deref(), Some(expected));
    }
    assert!(web::resolve("not a shortcut", 0, false).is_none());
    assert!(web::resolve("місяць", 1, true)
        .unwrap()
        .starts_with("https://duckduckgo.com/?q="));
    assert!(web::resolve("rust", 2, true)
        .unwrap()
        .starts_with("https://www.bing.com/search?q="));
}
#[test]
fn reject_external_schemes_and_credentials() {
    for url in [
        "",
        "file:///C:/",
        "mailto:a@b.com",
        "javascript:alert(1)",
        "https://a:b@host.example",
        "data:text/html,hi",
        "https://",
        "ftp://example.com",
        "C:\\Temp\\a.txt",
    ] {
        assert!(!web::is_site(url));
        assert_eq!(web::resolve(url, 0, true), None, "{url}");
    }
}
#[test]
fn profile_round_trip_and_limits() {
    let root = std::env::temp_dir().join(format!(
        "vesper-rust041-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut p = Profile::default();
    p.tabs = vec![
        Link::new("Note", "https://example.org/"),
        Link::default(),
        Link::new("Invalid", "file:///tmp"),
    ];
    p.selected = 1;
    p.prefs.theme = 2;
    p.prefs.sleep = 15;
    p.prefs.engine = 1;
    p.history = vec![p.tabs[0].clone(); 305];
    p.favorites.push(p.tabs[0].clone());
    p.notes = "Text • ☾".into();
    p.save(&root).unwrap();
    let mut saved = Profile::load(&root).unwrap();
    assert_eq!(saved.tabs.len(), 2);
    assert_eq!(saved.selected, 1);
    assert_eq!(saved.prefs.theme, 2);
    assert_eq!(saved.history.len(), 300);
    assert_eq!(saved.favorites.len(), 1);
    assert_eq!(saved.notes, p.notes);
    assert_eq!(saved.prefs.sleep, 15);
    assert_eq!(saved.prefs.engine, 1);
    saved.prefs.restore = false;
    saved.save(&root).unwrap();
    assert!(Profile::load(&root).unwrap().tabs.is_empty());
    std::fs::remove_file(root.join("profile.json")).unwrap();
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn invalid_preferences_do_not_select_unsafe_paths() {
    let mut p = profile::Options {
        theme: 255,
        accent: "oops".into(),
        custom: "../x".into(),
        wallpaper: 2,
        sleep: 16,
        engine: 4,
        ..Default::default()
    };
    p.sanitize();
    assert_eq!(p.theme, 0);
    assert_eq!(p.wallpaper, 0);
    assert_eq!(p.accent, "#C0CCDE");
    assert!(p.custom.is_empty());
    assert_eq!(p.sleep, 5);
    assert_eq!(p.engine, 0);
}
#[test]
fn saver_exception_hosts() {
    for (s, expected) in [
        ("example.org", Some("example.org")),
        ("https://Mail.Example.org/inbox", Some("mail.example.org")),
        ("[*.]example.org", Some("example.org")),
        ("*.example.org", Some("example.org")),
        ("example.org.", Some("example.org")),
        ("localhost:8080", Some("localhost")),
        ("", None),
        ("a b.org", None),
        ("user@example.org", None),
        ("file:///C:/", None),
        ("javascript:alert(1)", None),
        ("*", None),
    ] {
        assert_eq!(saver::host(s).as_deref(), expected, "{s}");
    }
}
#[test]
fn saver_exception_matching() {
    let list = vec!["example.org".to_string()];
    assert!(saver::matches_site("https://example.org/a", &list));
    assert!(saver::matches_site("https://www.example.org/", &list));
    assert!(!saver::matches_site("https://badexample.org/", &list));
    assert!(!saver::matches_site("https://example.org.evil.com/", &list));
    assert!(!saver::matches_site("https://other.net/", &[]));
    // An unparsable address is treated as an exception, so it never gets discarded.
    assert!(saver::matches_site("not a url", &list));
}
#[test]
fn saver_modes_and_old_profiles() {
    use saver::Mode;
    assert_eq!(Mode::Off.minutes(false), None);
    assert_eq!(Mode::Freeze.minutes(true), None);
    assert_eq!(Mode::Moderate.minutes(false), Some(60));
    assert_eq!(Mode::Balanced.minutes(false), Some(30));
    assert_eq!(Mode::Balanced.minutes(true), Some(5));
    assert_eq!(Mode::Maximum.minutes(true), Some(1));
    // 0.4.1 profile without the new fields.
    let old: Profile = serde_json::from_str(
        r#"{"prefs":{"theme":1,"sleep":15},"tabs":[{"title":"A","url":"https://example.org/"}]}"#,
    )
    .unwrap();
    assert_eq!(old.prefs.saver, Mode::Balanced);
    assert!(old.prefs.exceptions.is_empty() && old.prefs.rings);
    assert!(!old.tabs[0].pinned);
    // Unknown mode keeps the rest of the profile.
    let odd: Profile =
        serde_json::from_str(r#"{"prefs":{"theme":2,"saver":"turbo"},"notes":"x"}"#).unwrap();
    assert_eq!(odd.prefs.saver, Mode::Balanced);
    assert_eq!(odd.prefs.theme, 2);
    assert_eq!(odd.notes, "x");
    let mut o = profile::Options {
        exceptions: vec!["B.org".into(), "b.org".into(), "bad host".into(), "a.org".into()],
        ..Default::default()
    };
    o.sanitize();
    assert_eq!(o.exceptions, ["a.org", "b.org"]);
    let saved = serde_json::to_string(&Mode::Maximum).unwrap();
    assert_eq!(saved, "\"maximum\"");
}
#[test]
fn security_bidi_https_filters_and_downloads() {
    // BiDi spoofing characters must be rejected.
    let spoof = "https://example.org/\u{202E}txt.exe";
    assert!(security::has_bidi(spoof));
    assert!(!web::is_site(spoof));
    assert_eq!(web::resolve(spoof, 0, true), None);

    // HTTPS-Only upgrades non-loopback HTTP, keeps loopback HTTP intact.
    assert_eq!(
        security::upgrade_https("http://example.org/a").as_deref(),
        Some("https://example.org/a")
    );
    assert_eq!(security::upgrade_https("http://localhost:8080/a"), None);
    assert_eq!(security::upgrade_https("http://127.0.0.1/p1"), None);
    assert_eq!(security::upgrade_https("https://example.org/a"), None);

    // AdBlock and Tracker filters match apex and subdomains without false positives.
    security::sync_flags(&profile::Options::default());
    assert!(security::should_block_subresource(
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"
    ));
    assert!(security::should_block_subresource(
        "https://www.google-analytics.com/analytics.js"
    ));
    assert!(!security::should_block_subresource("https://github.com/"));
    assert!(!security::should_block_subresource(
        "https://notgooglesyndication.com/a.js"
    ));

    // Risky executable downloads.
    assert!(security::is_risky_download("C:\\Downloads\\setup.EXE"));
    assert!(security::is_risky_download("https://a.test/run.ps1?v=1"));
    assert!(!security::is_risky_download("C:\\Downloads\\photo.png"));
    assert!(!security::is_risky_download("https://a.test/archive.zip"));
}
#[test]
fn security_dpapi_profile_encryption_and_memory_history() {
    let raw = b"secret vesper profile payload";
    let enc = security::protect_bytes(raw).expect("DPAPI protect");
    assert!(enc.starts_with(b"VSP1"));
    assert_ne!(&enc[4..], raw);
    assert_eq!(security::unprotect_bytes(&enc).as_deref(), Some(&raw[..]));

    // Encrypted profile round-trip + in-memory history.
    let root = std::env::temp_dir().join(format!(
        "vesper-sec-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut p = Profile::default();
    p.prefs.encrypt_profile = true;
    p.prefs.memory_history = true;
    p.notes = "Private note".into();
    p.history.push(Link::new("Example", "https://example.org/"));
    p.save(&root).unwrap();
    let on_disk = std::fs::read(root.join("profile.json")).unwrap();
    assert!(on_disk.starts_with(b"VSP1"));
    let loaded = Profile::load(&root).unwrap();
    assert_eq!(loaded.notes, "Private note");
    assert!(loaded.history.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
