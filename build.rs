use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/cef_bridge.c");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let cef_root = manifest_dir.join(".build").join("cef_sdk").join("CEF");
    let libcef_dir = cef_root.join("x64").join("release");

    let obj = out_dir.join("cef_bridge.obj");
    let lib = out_dir.join("cef_bridge.lib");
    let src = manifest_dir.join("src").join("cef_bridge.c");

    // Compile cef_bridge.c using MSVC cl.exe (already in PATH via build.ps1 / VS env)
    let cl = env::var("VESPER_CL").unwrap_or_else(|_| "cl.exe".into());
    let lib_exe = env::var("VESPER_LIB").unwrap_or_else(|_| "lib.exe".into());

    let status = Command::new(&cl)
        .args([
            "/nologo",
            "/c",
            "/O2",
            "/MD",
            "/W3",
            "/DUNICODE",
            "/D_UNICODE",
            "/DWIN32",
            "/D_WIN32",
            &format!("/I{}", cef_root.display()),
            &format!("/Fo{}", obj.display()),
        ])
        .arg(&src)
        .status()
        .expect("Failed to run cl.exe");
    assert!(status.success(), "cl.exe failed compiling cef_bridge.c");

    let status = Command::new(&lib_exe)
        .args(["/nologo", &format!("/OUT:{}", lib.display())])
        .arg(&obj)
        .status()
        .expect("Failed to run lib.exe");
    assert!(status.success(), "lib.exe failed archiving cef_bridge.lib");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", libcef_dir.display());
    println!("cargo:rustc-link-lib=static=cef_bridge");
    println!("cargo:rustc-link-lib=dylib=libcef");
    println!("cargo:rustc-link-lib=dylib=user32");

    println!("cargo:rerun-if-changed=assets/Vesper.ico");
    winresource::WindowsResource::new()
        .set_manifest(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" /></dependentAssembly></dependency>
</assembly>"#)
        .set_icon("assets/Vesper.ico")
        .set("ProductName", "Vesper")
        .set("FileDescription", "Vesper Browser (Native CEF)")
        .compile()
        .unwrap();
}
