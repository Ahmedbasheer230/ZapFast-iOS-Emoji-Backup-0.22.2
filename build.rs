//! Compiles translations and embeds the icon and version information in
//! Windows executables.

fn main() {
    let custom = std::path::Path::new("assets/fonts/ChatEmoji.ttf");
    println!("cargo:rerun-if-changed=assets/fonts");
    let font = if custom.is_file() {
        "ChatEmoji.ttf"
    } else {
        "NotoColorEmoji.ttf"
    };
    println!("cargo:rustc-env=ZAPFAST_EMOJI_FONT=../assets/fonts/{font}");
    fastframe_i18n::build::compile_catalogs("assets/i18n");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/windows/zapfast.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/zapfast.ico")
            .set("ProductName", "ZapFast")
            .set("FileDescription", "ZapFast");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
