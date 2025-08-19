use release_dep::{get_release, Config};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config {
        package: "pie-boot-loader-aarch64",
        version: "0.2.0",
        repo: &["https://gitee.com/zr233/somehal"],
        download_dir: Some("./target/downloads"), // 指定下载目录
        timeout: None,                            // 使用默认超时时间 30 秒
    };

    match get_release(config) {
        Ok(release_dep) => {
            println!("Found release:");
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
