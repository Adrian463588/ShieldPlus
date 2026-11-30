use shieldplus_scanner::YaraScanner;

#[test]
fn yara_x_matches_a_benign_test_rule() {
    let scanner = YaraScanner::compile_rule(
        r#"
            rule shieldplus_benign_test_fixture {
                strings:
                    $marker = "SHIELDPLUS_BENIGN_FIXTURE"
                condition:
                    $marker
            }
        "#,
    )
    .expect("benign test rule should compile");

    let matches = scanner
        .scan_bytes(b"fixture: SHIELDPLUS_BENIGN_FIXTURE")
        .expect("benign fixture should scan");

    assert_eq!(matches, ["shieldplus_benign_test_fixture"]);
}
