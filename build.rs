use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let sdk_base = env::var("EDSDK_PATH")
        .unwrap_or_else(|_| format!("{}/EDSDK132010CD(13.20.10)", manifest_dir));

    let (header_path, lib_path, clang_defines) = get_platform_config(&sdk_base);

    println!("cargo:rustc-link-search=native={}", lib_path);

    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-lib=framework=EDSDK");
    }
    #[cfg(not(target_os = "macos"))]
    {
        println!("cargo:rustc-link-lib=dylib=EDSDK");
    }

    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-env-changed=EDSDK_PATH");

    let wrapper_path = format!("{}/wrapper.h", manifest_dir);

    let mut builder = bindgen::Builder::default()
        .header(&wrapper_path)
        .clang_arg("-xc++")
        .clang_arg("-std=c++14")
        .clang_arg(format!("-I{}", header_path))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("Eds.*")
        .allowlist_type("Eds.*")
        .allowlist_type("kEds.*")
        .allowlist_var("kEds.*")
        .allowlist_var("EDS_.*")
        .rustified_enum("EdsDataType")
        .rustified_enum("EdsSeekOrigin")
        .rustified_enum("EdsAccess")
        .rustified_enum("EdsFileCreateDisposition")
        .rustified_enum("EdsImageType")
        .rustified_enum("EdsImageSize")
        .rustified_enum("EdsCompressQuality")
        .rustified_enum("EdsEvfAf")
        .rustified_enum("EdsShutterButton")
        .rustified_enum("EdsEvfDriveLens")
        .rustified_enum("EdsDrivePowerZoom")
        .rustified_enum("EdsEvfDepthOfFieldPreview")
        .derive_default(true)
        .derive_debug(true);

    for define in clang_defines {
        builder = builder.clang_arg(define);
    }

    let bindings = builder
        .generate()
        .expect("Unable to generate EDSDK bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("edsdk_bindings.rs"))
        .expect("Failed to write bindings");
}

fn get_platform_config(sdk_base: &str) -> (String, String, Vec<String>) {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        let header_path = format!("{}/Windows/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Windows/EDSDK_64/Library", sdk_base);
        let defines = vec!["-D_MSC_VER=1900".to_string(), "-DWIN64".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(all(target_os = "windows", target_arch = "x86"))]
    {
        let header_path = format!("{}/Windows/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Windows/EDSDK/Library", sdk_base);
        let defines = vec!["-D_MSC_VER=1900".to_string(), "-DWIN32".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let header_path = format!("{}/Linux/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Linux/EDSDK/Library/x86_64", sdk_base);
        let defines = vec!["-DTARGET_OS_LINUX=1".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(all(target_os = "linux", target_arch = "arm"))]
    {
        let header_path = format!("{}/Linux/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Linux/EDSDK/Library/ARM32", sdk_base);
        let defines = vec!["-DTARGET_OS_LINUX=1".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        let header_path = format!("{}/Linux/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Linux/EDSDK/Library/ARM64", sdk_base);
        let defines = vec!["-DTARGET_OS_LINUX=1".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(target_os = "macos")]
    {
        // macOS SDK needs to be manually extracted from the DMG
        // Default path assumes it's extracted to the SDK base directory
        let header_path = format!("{}/Macintosh/EDSDK/Header", sdk_base);
        let lib_path = format!("{}/Macintosh/EDSDK/Framework", sdk_base);
        let defines = vec!["-D__MACOS__=1".to_string()];
        (header_path, lib_path, defines)
    }

    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "arm"),
        all(target_os = "linux", target_arch = "aarch64"),
        target_os = "macos"
    )))]
    {
        compile_error!(
            "Unsupported platform for EDSDK. Supported: Windows (x86/x64), Linux (x86_64/ARM32/ARM64), macOS"
        );
    }
}
