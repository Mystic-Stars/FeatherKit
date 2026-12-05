//! Windows resource embedding (application icon & version metadata).

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icons/icon.ico");
    #[cfg(target_os = "windows")]
    {
        let icon_path = std::path::Path::new("../../assets/icons/icon.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(icon_path.to_str().unwrap_or("../../assets/icons/icon.ico"));
            res.set("ProductName", "FeatherKit");
            res.set(
                "FileDescription",
                "FeatherKit - Lightweight Developer Toolkit",
            );
            if let Err(err) = res.compile() {
                println!("cargo:warning=failed to embed Windows icon resource: {err}");
            }
        }
    }
}
