use cortex::Config;
fn cfg(base: &str, write: &str, key: &str) -> cortex::Result<Config> {
    Config::parse(|k| {
        Some(
            match k {
                "CORTEX_BASE_URL" => base,
                "CORTEX_DISCOVER" => "0",
                "CORTEX_WRITE" => write,
                "CORTEX_API_KEY" => key,
                "CORTEX_API_USERNAME" => "viewer",
                "CORTEX_RELATED_CATEGORY_IDS" => return None,
                _ => "7",
            }
            .to_string(),
        )
    })
}
#[test]
fn boundaries() {
    let c = cfg("https://example.org/forum", "0", "secret-token").unwrap();
    assert_eq!(
        c.api("api/sessions/current").unwrap().path(),
        "/forum/api/sessions/current"
    );
    for p in [
        "/api/foo",
        "//other.org/forum/api/x",
        "api/../../else",
        "api/%2F..",
    ] {
        assert!(c.api(p).is_err())
    }
    assert!(!format!("{c:?}").contains("secret-token"));
    for (url, w, k) in [
        ("http://example.org", "0", "x"),
        ("https://example.org", "yes", "x"),
        ("https://example.org", "0", ""),
        ("https://user@localhost", "1", "x"),
    ] {
        assert!(cfg(url, w, k).is_err())
    }
}
#[test]
fn output() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cortex"))
        .env_clear()
        .env("CORTEX_API_KEY", "secret-token")
        .output()
        .unwrap();
    assert!(!output.status.success());
    for bytes in [output.stdout, output.stderr] {
        assert!(!String::from_utf8_lossy(&bytes).contains("secret-token"))
    }
}

#[test]
fn related_categories_are_explicit_and_bounded() {
    let parse = |ids: &str, discover: &str| {
        Config::parse(|key| {
            Some(
                match key {
                    "CORTEX_BASE_URL" => "https://example.org",
                    "CORTEX_RELATED_CATEGORY_IDS" => ids,
                    "CORTEX_DISCOVER" => discover,
                    "CORTEX_WRITE" => "0",
                    _ => "7",
                }
                .to_owned(),
            )
        })
    };
    assert_eq!(parse("8,9", "0").unwrap().related_categories, [8, 9]);
    for ids in [
        "",
        "8,",
        "0",
        "7",
        "8,08",
        "wrong",
        "10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25",
    ] {
        assert!(parse(ids, "0").is_err());
    }
    assert!(parse("8", "1").is_err());
}
