//! Contract tests for the migrated `OrthoConfig` dependency graph.
//!
//! Splitters aligns its direct requirement and every resolved `OrthoConfig`
//! crate at the release named here. Reading the manifest and lockfile through
//! capability handles makes an accidental downgrade, a second resolved
//! version, or a lost default-feature selection fail the suite rather than
//! reach review.

use std::error::Error;

use cap_std::{ambient_authority, fs::Dir};

/// The `OrthoConfig` release this repository targets.
const EXPECTED_VERSION: &str = "0.12.0";

/// The crates that `ortho_config` owns and that must resolve with it.
const OWNED_CRATES: [&str; 3] = ["ortho_config", "ortho_config_macros", "ortho_l10n"];

/// The result of a reader, which the tests propagate with `?`.
type Read<T> = Result<T, Box<dyn Error>>;

/// Reads a TOML file relative to the crate manifest directory.
fn read_toml(path: &str) -> Read<toml::Value> {
    let root = Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())?;
    Ok(toml::from_str(&root.read_to_string(path)?)?)
}

#[test]
fn the_manifest_requires_the_migrated_release_with_default_features() {
    let manifest = read_toml("Cargo.toml").expect("Cargo.toml must be readable");
    let dependency = manifest
        .get("dependencies")
        .and_then(|dependencies| dependencies.get("ortho_config"))
        .expect("Cargo.toml must declare an ortho_config dependency");
    let requirement = dependency
        .as_str()
        .or_else(|| dependency.get("version").and_then(toml::Value::as_str))
        .expect("the ortho_config dependency must name a version");
    assert_eq!(
        requirement, EXPECTED_VERSION,
        "the manifest must require the migrated release",
    );
    assert!(
        dependency.as_table().is_none_or(|table| {
            table.get("features").is_none()
                && table.get("default-features").and_then(toml::Value::as_bool) != Some(false)
        }),
        "the dependency must keep OrthoConfig's default features",
    );
}

#[test]
fn the_lockfile_resolves_one_version_of_each_orthoconfig_crate() {
    let lockfile = read_toml("Cargo.lock").expect("Cargo.lock must be readable");
    let packages = lockfile
        .get("package")
        .and_then(toml::Value::as_array)
        .expect("Cargo.lock must contain package records");
    for name in OWNED_CRATES {
        let versions = packages
            .iter()
            .filter(|package| package.get("name").and_then(toml::Value::as_str) == Some(name))
            .filter_map(|package| package.get("version").and_then(toml::Value::as_str))
            .collect::<Vec<_>>();
        assert_eq!(
            versions,
            [EXPECTED_VERSION],
            "Cargo.lock must resolve exactly one {name} at {EXPECTED_VERSION}",
        );
    }
}
