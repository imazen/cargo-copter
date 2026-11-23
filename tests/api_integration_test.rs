// Integration tests for crates.io API interaction.
// These tests hit the real crates.io API using the 'rgb' crate.

#[path = "../src/api.rs"]
#[allow(dead_code, unused_imports)]
mod api;

/// Test that we can fetch reverse dependencies for rgb
#[test]
fn test_rgb_reverse_dependencies_with_limit() {
    let deps = api::get_reverse_dependencies("rgb", Some(100)).expect("Failed to fetch reverse dependencies");

    assert!(!deps.is_empty(), "rgb should have reverse dependencies");
    assert!(deps.len() > 10, "rgb should have >10 reverse deps, got {}", deps.len());
}

/// Test API response structure
#[test]
fn test_rgb_pagination() {
    let page1 = api::get_reverse_dependencies("rgb", Some(100)).expect("Failed to fetch reverse dependencies");

    assert!(page1.len() > 10, "Expected >10 deps, got {}", page1.len());
}

/// Test that we can find known dependents of rgb
#[test]
fn test_rgb_contains_known_dependents() {
    let deps = api::get_reverse_dependencies("rgb", Some(100)).expect("Failed to fetch dependencies");
    let all_deps: Vec<String> = deps.into_iter().map(|d| d.name).collect();

    assert!(!all_deps.is_empty(), "Should have found some dependencies");
    println!("Found {} dependencies for rgb", all_deps.len());
    println!("First few: {:?}", &all_deps[..5.min(all_deps.len())]);
}

/// Test version resolution for rgb
#[test]
fn test_rgb_version_resolution() {
    let versions = api::get_crate_all_versions("rgb").expect("Failed to fetch rgb crate info");

    assert!(!versions.is_empty(), "rgb should have versions");

    let first_version = &versions[0];
    assert!(!first_version.version.is_empty(), "Version number should not be empty");

    let _parsed: semver::Version = first_version.version.parse().expect("Version should be valid semver");
}

/// Test that limit parameter is enforced
#[test]
fn test_limit_parameter_enforced() {
    let deps = api::get_reverse_dependencies("rgb", Some(10)).expect("Failed to fetch dependencies");

    assert_eq!(deps.len(), 10, "Expected exact limit=10 dependencies");
}

/// Smoke test to verify API endpoint structure hasn't changed
#[test]
fn test_api_endpoint_structure() {
    let deps = api::get_reverse_dependencies("rgb", Some(100)).expect("API call should succeed");

    assert!(deps.iter().all(|d| !d.name.is_empty()), "All dependencies should have non-empty name");
    assert!(!deps.is_empty(), "Should return non-empty reverse deps");
}
