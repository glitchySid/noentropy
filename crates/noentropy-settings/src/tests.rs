use super::config::*;
use super::prompt::Prompter;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn test_config_serialization() {
    let config = Config {
        download_folder: PathBuf::from("/test/path"),
        categories: default_categories(),
    };

    let toml_str = toml::to_string_pretty(&config).unwrap();
    assert!(toml_str.contains("test_key_12345"));

    let deserialized: Config = toml::from_str(&toml_str).unwrap();
    assert_eq!(config.download_folder, deserialized.download_folder);
    assert_eq!(config.categories, deserialized.categories);
}



#[test]
fn test_validate_folder_path_valid() {
    let temp_dir = tempfile::tempdir().unwrap();
    assert!(Prompter::validate_folder_path(temp_dir.path()));
}

#[test]
fn test_validate_folder_path_invalid() {
    assert!(!Prompter::validate_folder_path(Path::new(
        "/nonexistent/path/that/does/not/exist"
    )));

    let temp_file = tempfile::NamedTempFile::new().unwrap();
    assert!(!Prompter::validate_folder_path(temp_file.path()));
}

#[test]
fn test_expand_home_with_tilde() {
    if let Some(base_dirs) = directories::BaseDirs::new() {
        let home = base_dirs.home_dir();
        let expanded = Prompter::expand_home("~/test/path");
        assert!(expanded.starts_with(home.to_string_lossy().as_ref()));
        assert!(expanded.contains("test/path"));
    }
}

#[test]
fn test_expand_home_without_tilde() {
    let expanded = Prompter::expand_home("/absolute/path");
    assert_eq!(expanded, "/absolute/path");

    let expanded = Prompter::expand_home("relative/path");
    assert_eq!(expanded, "relative/path");
}

#[test]
fn test_get_default_downloads_folder() {
    let path = Prompter::get_default_downloads_folder();
    assert!(path.ends_with("Downloads"));
}
