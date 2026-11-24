#![allow(clippy::expect_used)]

use std::{fs::File, time::SystemTime};

fn main() {
    println!("cargo:warning=Debug: Common build script is running!");

    // Touch the assets file so `include_dir!()`` will update.
    let assets_file = File::open("src/assets.rs").expect("Failed to open assets.rs");
    assets_file
        .set_modified(SystemTime::now())
        .expect("Failed to set modified on assets.rs");
}
