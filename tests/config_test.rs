use sli::config::{Config, Repository};
use std::path::PathBuf;

#[test]
fn test_serialization() {
    let mut config = Config::default();
    config.repositories.push(Repository {
        name: "test-repo".to_string(),
        path: PathBuf::from("/path/to/test-repo"),
    });

    let serialized = toml::to_string(&config).unwrap();
    assert!(serialized.contains("name = \"test-repo\""));
    assert!(serialized.contains("path = \"/path/to/test-repo\""));

    let deserialized: Config = toml::from_str(&serialized).unwrap();
    assert_eq!(deserialized.repositories.len(), 1);
    assert_eq!(deserialized.repositories[0].name, "test-repo");
    assert_eq!(deserialized.repositories[0].path, PathBuf::from("/path/to/test-repo"));
}
