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
