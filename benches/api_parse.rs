#[path = "../src/api.rs"]
#[allow(dead_code, unused_imports)]
mod api;

use std::fmt::Write as _;
use zenbench::prelude::*;

fn sample_crate_json(n_versions: usize) -> String {
    let mut versions = String::with_capacity(n_versions * 512);
    for i in 0..n_versions {
        if i > 0 {
            versions.push(',');
        }
        let yanked = i % 9 == 0;
        let pre = if i % 7 == 0 { "-alpha.1" } else { "" };
        let _ = write!(
            versions,
            r#"{{"crate":"rgb","created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-02T00:00:00Z","dl_path":"/api/v1/crates/rgb/0.8.{i}/download","downloads":{},"features":{{"default":[],"std":[]}},"id":{},"num":"0.8.{i}{pre}","yanked":{yanked},"license":"MIT","readme_path":"/readme","links":{{"dependencies":"/d","version_downloads":"/vd","authors":"/a"}},"crate_size":42000,"published_by":null,"rust_version":"1.85","audit_actions":[],"checksum":"deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef"}}"#,
            10_000 + (i as u64) * 137,
            1000 + i
        );
    }
    format!(
        r#"{{"categories":[],"crate":{{"id":"rgb","name":"rgb","updated_at":"2026-01-02T00:00:00Z","versions":[1],"keywords":[],"categories":[],"badges":[],"created_at":"2017-01-01T00:00:00Z","downloads":9999999,"recent_downloads":123456,"default_version":"0.8.52","num_versions":{n_versions},"yanked":false,"max_version":"0.8.52","max_stable_version":"0.8.52","newest_version":"0.8.52","description":"RGB struct","homepage":null,"documentation":null,"repository":"https://github.com/kornelski/rust-rgb","links":{{"version_downloads":"/vd","versions":null,"owners":"/o","owner_team":"/ot","owner_user":"/ou","reverse_dependencies":"/rd"}},"exact_match":false}},"keywords":[],"versions":[{versions}]}}"#
    )
}

fn bench_api_parse(suite: &mut Suite) {
    let json: &'static str = Box::leak(sample_crate_json(60).into_boxed_str());
    let parsed = api::parse_crate_versions_json(json).unwrap();
    assert!(!parsed.is_empty());

    suite.group("crates_io_json_parse", |g| {
        g.throughput(Throughput::Bytes(json.len() as u64));
        if cfg!(debug_assertions) || std::env::args().any(|arg| arg == "--test") {
            let c = g.config();
            c.min_rounds(1).max_rounds(1);
            c.warmup_time(std::time::Duration::ZERO);
            c.min_iterations = 1;
            c.max_iterations = 1;
        }
        g.bench("parse_crate_versions_60", move |b| {
            b.iter(|| zenbench::black_box(api::parse_crate_versions_json(json).unwrap()))
        });
    });
}

zenbench::main!(bench_api_parse);
