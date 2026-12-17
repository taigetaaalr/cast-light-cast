use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("cast_light_cast")
        .unwrap()
        .assert()
        .success();
}