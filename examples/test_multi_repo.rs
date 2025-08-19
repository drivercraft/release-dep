use std::time::Duration;

use release_dep::{get_release, Config};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing multiple repositories with concurrent fetch and timeout...");

    let config = Config {
        package: "pie-boot-loader-aarch64",
        version: "0.2.0",
        download_dir: Some("./target/downloads"),
        repo: &[
            "https://gitee.com/zr233/somehal",
            "https://github.com/rcore-os/somehal",
        ],
        timeout: Some(Duration::from_secs(30)),
    };

    println!("Will try to fetch release from both Gitee and GitHub concurrently...");

    match get_release(config) {
        Ok(release_dep) => {
            println!("Successfully found release:");
            println!("  Name: {}", release_dep.name);
            println!("  Version: {}", release_dep.version);
            println!("  Binary: {:?}", release_dep.binary);
        }
        Err(e) => {
            println!("Error: {e}");
        }
    }

    Ok(())
}
