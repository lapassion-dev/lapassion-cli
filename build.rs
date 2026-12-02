fn main() {
    println!("cargo:rerun-if-env-changed=LAPASSION_POOL_URL");
    let pool_url = std::env::var("LAPASSION_POOL_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "https://lapassion.dev".into());
    println!("cargo:rustc-env=LAPASSION_POOL_URL_EMBEDDED={pool_url}");
}
