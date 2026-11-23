/// API module for interacting with crates.io.
///
/// Uses `ureq` + minimal `serde` structs directly (avoiding `crates_io_api`'s
/// reqwest/tokio/hyper stack) while enforcing a 1s minimum spacing between
/// requests per crates.io API policy.
use log::debug;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const USER_AGENT: &str = "cargo-copter/0.3.0 (https://github.com/imazen/cargo-copter)";
const CRATES_IO_PAGE_SIZE: usize = 100;
const MAX_API_PAGES: usize = 100; // Safety limit: don't fetch more than 10,000 deps
const RATE_LIMIT_MIN_GAP: Duration = Duration::from_millis(1000);

static LAST_API_CALL: Mutex<Option<Instant>> = Mutex::new(None);

fn crates_io_get(url: &str) -> Result<String, String> {
    {
        let mut last = LAST_API_CALL.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = *last {
            let elapsed = prev.elapsed();
            if elapsed < RATE_LIMIT_MIN_GAP {
                std::thread::sleep(RATE_LIMIT_MIN_GAP - elapsed);
            }
        }
        *last = Some(Instant::now());
    }

    let mut resp =
        ureq::get(url).header("User-Agent", USER_AGENT).call().map_err(|e| format!("HTTP request failed: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("Failed to read HTTP response: {e}"))
}

#[derive(Deserialize)]
struct ApiCrateVersion {
    num: String,
    downloads: u64,
    yanked: bool,
}

#[derive(Deserialize)]
struct ApiCrateResponse {
    versions: Vec<ApiCrateVersion>,
}

#[derive(Deserialize)]
struct ApiRevDepLink {
    version_id: u64,
}

#[derive(Deserialize)]
struct ApiRevDepVersion {
    id: u64,
    #[serde(rename = "crate")]
    crate_name: String,
    downloads: u64,
}

#[derive(Deserialize)]
struct ApiRevDepMeta {
    #[serde(default)]
    total: usize,
}

#[derive(Deserialize)]
struct ApiReverseDepsResponse {
    dependencies: Vec<ApiRevDepLink>,
    versions: Vec<ApiRevDepVersion>,
    #[serde(default = "default_meta")]
    meta: ApiRevDepMeta,
}

fn default_meta() -> ApiRevDepMeta {
    ApiRevDepMeta { total: 0 }
}

/// A reverse dependency (crate that depends on our crate)
#[derive(Debug, Clone)]
pub struct ReverseDependency {
    pub name: String,
    pub downloads: u64,
}

/// Parse one page of crates.io `/reverse_dependencies` JSON into reverse dependencies and page total.
pub fn parse_reverse_dependencies_page_json(body: &str) -> Result<(Vec<ReverseDependency>, usize, usize), String> {
    let parsed: ApiReverseDepsResponse =
        serde_json::from_str(body).map_err(|e| format!("Failed to parse reverse dependencies JSON: {e}"))?;

    let raw_count = parsed.dependencies.len();
    let by_id: HashMap<u64, (&str, u64)> =
        parsed.versions.iter().map(|v| (v.id, (v.crate_name.as_str(), v.downloads))).collect();

    let mut page_deps = Vec::with_capacity(raw_count);
    for dep in &parsed.dependencies {
        if let Some(&(crate_name, downloads)) = by_id.get(&dep.version_id) {
            page_deps.push(ReverseDependency { name: crate_name.to_owned(), downloads });
        }
    }

    Ok((page_deps, raw_count, parsed.meta.total))
}

/// Get reverse dependencies with pagination and optional limiting
///
/// This uses the paginated API to avoid downloading all reverse deps at once.
/// Results are sorted by download count descending and limited to the requested amount.
///
/// # Arguments
/// * `crate_name` - The crate to find reverse dependencies for
/// * `limit` - Maximum number of dependents to return (default: all)
pub fn get_reverse_dependencies(crate_name: &str, limit: Option<usize>) -> Result<Vec<ReverseDependency>, String> {
    debug!("fetching reverse dependencies for {}", crate_name);

    let mut all_deps = Vec::new();

    // Determine how many pages we need
    let max_pages = match limit {
        Some(lim) => lim.div_ceil(CRATES_IO_PAGE_SIZE),
        None => MAX_API_PAGES,
    };

    for page in 1..=max_pages {
        debug!("fetching page {} of reverse dependencies", page);

        let url = format!(
            "https://crates.io/api/v1/crates/{crate_name}/reverse_dependencies?page={page}&per_page={CRATES_IO_PAGE_SIZE}"
        );
        let body = crates_io_get(&url).map_err(|e| format!("Failed to fetch reverse dependencies: {e}"))?;
        let (mut page_deps, page_size, _total) = parse_reverse_dependencies_page_json(&body)?;

        debug!("got {} dependencies on page {}", page_size, page);
        all_deps.append(&mut page_deps);

        // If we got less than expected, we've reached the end
        if page_size < CRATES_IO_PAGE_SIZE {
            break;
        }

        // If we have enough, stop
        if let Some(lim) = limit
            && all_deps.len() >= lim
        {
            break;
        }
    }

    // Sort by downloads descending
    all_deps.sort_by_key(|d| std::cmp::Reverse(d.downloads));

    // Apply limit
    if let Some(lim) = limit {
        all_deps.truncate(lim);
    }

    debug!("found {} reverse dependencies for {}", all_deps.len(), crate_name);

    Ok(all_deps)
}

/// Get top N reverse dependencies sorted by download count
///
/// # Arguments
/// * `crate_name` - The crate to find reverse dependencies for
/// * `limit` - Number of top dependents to return
pub fn get_top_dependents(crate_name: &str, limit: usize) -> Result<Vec<ReverseDependency>, String> {
    get_reverse_dependencies(crate_name, Some(limit))
}

/// A version with its download count
#[derive(Debug, Clone)]
pub struct VersionDownloads {
    pub version: String,
    pub downloads: u64,
    pub yanked: bool,
}

/// Parse crates.io crate response JSON into all versions (including pre-release and yanked).
pub fn parse_all_crate_versions_json(body: &str) -> Result<Vec<VersionDownloads>, String> {
    let krate: ApiCrateResponse =
        serde_json::from_str(body).map_err(|e| format!("Failed to parse crate response JSON: {e}"))?;

    Ok(krate
        .versions
        .into_iter()
        .map(|v| VersionDownloads { version: v.num, downloads: v.downloads, yanked: v.yanked })
        .collect())
}

/// Fetch all published versions of a crate (including pre-releases and yanked flags).
pub fn get_crate_all_versions(crate_name: &str) -> Result<Vec<VersionDownloads>, String> {
    let url = format!("https://crates.io/api/v1/crates/{crate_name}");
    let body = crates_io_get(&url).map_err(|e| format!("Failed to fetch crate info for {crate_name}: {e}"))?;
    parse_all_crate_versions_json(&body)
}

/// Parse crates.io crate response JSON into filtered, download-sorted version entries.
pub fn parse_crate_versions_json(body: &str) -> Result<Vec<VersionDownloads>, String> {
    let all = parse_all_crate_versions_json(body)?;

    let mut versions: Vec<VersionDownloads> = all
        .into_iter()
        .filter(|v| !v.yanked)
        .filter(|v| {
            // Exclude pre-release versions
            semver::Version::parse(&v.version).map(|sv| sv.pre.is_empty()).unwrap_or(false)
        })
        .collect();

    versions.sort_by_key(|v| std::cmp::Reverse(v.downloads));
    Ok(versions)
}

/// Get all versions of a crate with download counts, sorted by downloads descending
///
/// Excludes yanked and pre-release versions by default.
pub fn get_version_downloads(crate_name: &str) -> Result<Vec<VersionDownloads>, String> {
    debug!("fetching version downloads for {}", crate_name);

    let url = format!("https://crates.io/api/v1/crates/{crate_name}");
    let body = crates_io_get(&url).map_err(|e| format!("Failed to fetch crate info for {}: {}", crate_name, e))?;

    let versions = parse_crate_versions_json(&body)?;

    debug!("found {} versions for {}", versions.len(), crate_name);
    Ok(versions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_dependency_structure() {
        let dep = ReverseDependency { name: "test-crate".to_string(), downloads: 1000 };
        assert_eq!(dep.name, "test-crate");
        assert_eq!(dep.downloads, 1000);
    }

    #[test]
    fn test_parse_crate_versions_filters_yanked_and_prerelease() {
        let json = r#"{
            "versions": [
                {"num": "0.1.0", "downloads": 100, "yanked": false},
                {"num": "0.2.0", "downloads": 500, "yanked": true},
                {"num": "0.3.0-alpha.1", "downloads": 900, "yanked": false},
                {"num": "0.1.1", "downloads": 400, "yanked": false}
            ]
        }"#;
        let versions = parse_crate_versions_json(json).unwrap();
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].version, "0.1.1");
        assert_eq!(versions[0].downloads, 400);
        assert_eq!(versions[1].version, "0.1.0");
    }

    #[test]
    fn test_parse_reverse_dependencies_page_joins_version_ids() {
        let json = r#"{
            "dependencies": [{"version_id": 10}, {"version_id": 20}],
            "versions": [
                {"id": 20, "crate": "beta", "downloads": 200},
                {"id": 10, "crate": "alpha", "downloads": 500}
            ],
            "meta": {"total": 2}
        }"#;
        let (deps, raw_len, total) = parse_reverse_dependencies_page_json(json).unwrap();
        assert_eq!(raw_len, 2);
        assert_eq!(total, 2);
        assert_eq!(deps[0].name, "alpha");
        assert_eq!(deps[0].downloads, 500);
        assert_eq!(deps[1].name, "beta");
    }
}
