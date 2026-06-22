//! Embeds the Windows application manifest into the binary.
//!
//! In **release** builds the manifest requests `requireAdministrator`, so
//! launching FrameHUD shows a single UAC prompt and the elevated process can
//! start the ETW session that reads the focused game's real FPS. In **debug**
//! builds it stays `asInvoker` so `cargo run` works without forcing elevation
//! (run the dev terminal as admin to exercise the ETW path).
//!
//! On non-Windows targets this is a no-op.

use embed_manifest::manifest::ExecutionLevel;
use embed_manifest::{embed_manifest, new_manifest};

fn main() {
    // `CARGO_CFG_WINDOWS` is set when the *target* OS is Windows.
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let release = std::env::var("PROFILE").as_deref() == Ok("release");
        let level = if release {
            ExecutionLevel::RequireAdministrator
        } else {
            ExecutionLevel::AsInvoker
        };
        embed_manifest(new_manifest("FrameHUD").requested_execution_level(level))
            .expect("failed to embed Windows manifest");
    }

    println!("cargo:rerun-if-changed=build.rs");
}
