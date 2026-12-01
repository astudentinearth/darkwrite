pub fn get_test_workspace_path() -> String {
    let test_dir = String::from(
        std::env::temp_dir()
            .join(format!(
                "dw-test-workspace-{}",
                uuid::Uuid::new_v4().to_string()
            ))
            .to_str()
            .unwrap(),
    );

    if std::fs::exists(&test_dir).unwrap() {
        std::fs::remove_dir_all(&test_dir).unwrap();
    }
    test_dir
}

/// Remove the test workspace. The existing String
/// instance is moved to prevent accidental re-use
/// within the test scope.
pub fn remove_test_workspace(test_dir: String) {
    std::fs::remove_dir_all(test_dir).unwrap();
}
