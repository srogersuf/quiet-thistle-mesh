use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("quiet_thistle_mesh")
        .unwrap()
        .assert()
        .success();
}