// SPDX-License-Identifier: EUPL-1.2

//! Records the source identity of the build for the reserved validation
//! sessions: `GRAND_COACH_BUILD_COMMIT`, else the current commit prefixed
//! with `development:`.

fn main() {
    println!("cargo:rerun-if-env-changed=GRAND_COACH_BUILD_COMMIT");
    let build = std::env::var("GRAND_COACH_BUILD_COMMIT").unwrap_or_else(|_| {
        std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| format!("development:{}", String::from_utf8_lossy(&o.stdout).trim()))
            .unwrap_or_else(|| "unknown-development-build".into())
    });
    println!("cargo:rustc-env=GRAND_COACH_BUILD_COMMIT={build}");
}
