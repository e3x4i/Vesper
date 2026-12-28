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
