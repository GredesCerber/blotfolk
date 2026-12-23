//! Puts the icon and the version into the exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/icon.ico")
            .set("ProductName", "Agent Guild")
            .set("FileDescription", "Agent Guild");
        if let Err(problem) = resource.compile() {
            // The app works without an icon; a missing resource compiler is no reason to stop.
            println!("cargo:warning=no icon in the exe: {problem}");
        }
    }
}
