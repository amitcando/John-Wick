fn main() {
    println!("cargo:rerun-if-changed=assets/icons/contract.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/icons/contract.ico")
        .set("CompanyName", env!("CARGO_PKG_AUTHORS"))
        .set("FileDescription", env!("CARGO_PKG_DESCRIPTION"))
        .set("ProductName", env!("CARGO_PKG_DESCRIPTION"))
        .set("OriginalFilename", "JohnWick.exe");
    r.compile()
        .expect("Windows SDK resource compilation failed");
}
