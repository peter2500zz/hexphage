use std::process::Command;
use winres::WindowsResource;


fn main() {
    let mut res = WindowsResource::new();

    res.set_icon("assets/logo.ico");

    res.set("ProductName", "Hexphage");
    res.set("FileDescription", "Hexphage dynamic link library injector");
    res.set("CompanyName", "GO+");
    res.set("LegalCopyright", "Copyright (C) 2025");

    res.compile().unwrap();

    let status = match Command::new("nmake")
        .current_dir("third_party/Detours")
        .status() {
        Ok(status) => status,
        Err(e) => panic!("nmake: {}", e),
    };

    if !status.success() {
        panic!("nmake build failed, exit code: {:?}", status.code());
    }

    let target = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    match target.as_str() {
        "x86" => println!("cargo:rustc-link-search={}", "./third_party/Detours/lib.X86"),
        "x86_64" => println!("cargo:rustc-link-search={}", "./third_party/Detours/lib.X64"),
        _ => panic!("Unsupported target architecture: {}", target),
    }
    println!("cargo:rustc-link-lib=static=detours");
    println!("cargo:rustc-link-lib=static=syelog");
}
