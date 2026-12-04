//! PHP 8.6 renamed the stream functions this extension calls directly
//! (`_php_stream_read` / `_php_stream_eof` became `php_stream_read` /
//! `php_stream_eof`). Detect the PHP version we build against and expose it as
//! the `php86` cfg, the same way ext-php-rs finds PHP: `php-config` (or
//! `$PHP_CONFIG`) first, then the `php` binary (or `$PHP`).

use std::env;
use std::process::Command;

fn run(cmd: &str, args: &[&str]) -> Option<u32> {
    let output = Command::new(cmd).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }

    String::from_utf8(output.stdout).ok()?.trim().parse().ok()
}

fn php_version_id() -> u32 {
    let php_config = env::var("PHP_CONFIG").unwrap_or_else(|_| "php-config".into());
    if let Some(id) = run(&php_config, &["--vernum"]) {
        return id;
    }

    let php = env::var("PHP").unwrap_or_else(|_| "php".into());
    run(&php, &["-r", "echo PHP_VERSION_ID;"]).expect(
        "could not determine the PHP version: put php-config or php on the PATH, or set PHP_CONFIG or PHP",
    )
}

fn main() {
    println!("cargo::rustc-check-cfg=cfg(php86)");
    println!("cargo::rerun-if-env-changed=PHP_CONFIG");
    println!("cargo::rerun-if-env-changed=PHP");
    println!("cargo::rerun-if-env-changed=PATH");

    if php_version_id() >= 80600 {
        println!("cargo::rustc-cfg=php86");
    }
}
