#[cfg(windows)]
fn main() {
    use std::{env, path::PathBuf, process::Command};

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let resource_file = manifest_dir.join("assets").join("windows-resource.rc");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource_object = out_dir.join(if msvc {
        "windows-resource.res"
    } else {
        "windows-resource.o"
    });
    let windres = env::var_os("WINDRES").unwrap_or_else(|| "windres".into());

    // MSVC merges .res inputs with GPUI's existing application manifest. A
    // windres COFF .rsrc object would instead shadow that resource directory.
    let status = if let Some(rc) = env::var_os("RC").filter(|_| msvc) {
        // CI can use the existing Windows SDK rather than installing MinGW.
        Command::new(&rc)
            .current_dir(&manifest_dir)
            .arg("/nologo")
            .arg("/fo")
            .arg(&resource_object)
            .arg(&resource_file)
            .status()
            .unwrap_or_else(|error| panic!("failed to run {:?}: {error}", rc))
    } else {
        Command::new(&windres)
            .current_dir(&manifest_dir)
            .arg("--input")
            .arg(&resource_file)
            .arg("--output")
            .arg(&resource_object)
            .arg(if msvc {
                "--output-format=res"
            } else {
                "--output-format=coff"
            })
            .status()
            .unwrap_or_else(|error| panic!("failed to run {:?}: {error}", windres))
    };

    assert!(status.success(), "windres failed with status {status}");
    println!("cargo:rustc-link-arg={}", resource_object.display());
    if msvc {
        // GPUI 0.3.10 already supplies RT_MANIFEST #1, including Common Controls
        // v6 and PerMonitorV2. Keep that single manifest; do not generate another.
        println!("cargo:rustc-link-arg-bin=chess_rust=/MANIFEST:NO");
    }
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-changed={}", resource_file.display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("assets").join("app-icon.ico").display()
    );
}

#[cfg(not(windows))]
fn main() {}
