use sli::config::{Config, Repository};
use std::path::PathBuf;

#[test]
fn test_serialization() {
    let mut config = Config::default();
    config.repositories.push(Repository {
        name: "tests-repo".to_string(),
        path: PathBuf::from("/path/to/tests-repo"),
    });

    let serialized = toml::to_string(&config).unwrap();
    assert!(serialized.contains("name = \"tests-repo\""));
    assert!(serialized.contains("path = \"/path/to/tests-repo\""));

    let deserialized: Config = toml::from_str(&serialized).unwrap();
    assert_eq!(deserialized.repositories.len(), 1);
    assert_eq!(deserialized.repositories[0].name, "tests-repo");
    assert_eq!(deserialized.repositories[0].path, PathBuf::from("/path/to/tests-repo"));
}
