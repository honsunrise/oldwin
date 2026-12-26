use std::fmt::Display;

#[derive(Debug, Clone, Copy)]
pub enum Subsystem {
    Console,
    Windows,
}

impl Subsystem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Console => "CONSOLE",
            Self::Windows => "WINDOWS",
        }
    }
}

impl Display for Subsystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Overrides the PE subsystem (and entry point for GUI binaries) on Windows MSVC.
///
/// Call this only from packages that define a binary target (`[[bin]]`), because
/// Cargo rejects `cargo:rustc-link-arg-bins` from library-only crates.
pub fn overwrite_subsystem(subsystem: Subsystem) {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap();

    if target_os != "windows" || target_env != "msvc" {
        println!("cargo:warning=Please Only Use OldWin on Windows MSVC!");
        return;
    }

    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    if !matches!(target_arch.as_str(), "x86" | "x86_64") {
        println!("cargo:warning=Unsupported Architecture!");
        return;
    }

    let os_version = if target_arch == "x86_64" && cfg!(feature = "xp") {
        ",5.2"
    } else if target_arch == "x86" && cfg!(feature = "xp") {
        ",5.1"
    } else if cfg!(any(
        feature = "vista",
        feature = "win7",
        feature = "win8",
        feature = "win10"
    )) {
        ",6.0"
    } else {
        "" // use toolchain default
    };
    println!("cargo:rustc-link-arg-bins=/SUBSYSTEM:{subsystem}{os_version}");
    if matches!(subsystem, Subsystem::Windows) {
        println!("cargo:rustc-link-arg-bins=/ENTRY:mainCRTStartup");
    }
}

/// Emits Cargo link directives for the enabled YY-Thunks and VC-LTL5 features.
///
/// Safe to call from both library-only (`rlib`) and binary packages.
pub fn inject() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    if target_os != "windows" || target_env != "msvc" {
        println!("cargo:warning=Please Only Use OldWin on Windows MSVC!");
        return;
    }

    let target_vendor = std::env::var("CARGO_CFG_TARGET_VENDOR").unwrap();
    match target_arch.as_str() {
        "x86" => {
            if cfg!(any(feature = "xp", feature = "vista", feature = "win7"))
                && target_vendor != "win7"
            {
                println!(
                    "cargo:warning=Use i686-win7-windows-msvc toolchain to build your project!"
                );
            }
        },
        "x86_64" => {
            if cfg!(any(feature = "xp", feature = "vista", feature = "win7"))
                && target_vendor != "win7"
            {
                println!(
                    "cargo:warning=Use x86_64-win7-windows-msvc toolchain to build your project!"
                );
            }
        },
        _ => {
            println!("cargo:warning=Unsupported Architecture!");
            return;
        },
    }

    let target_feature = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    if cfg!(feature = "vc-ltl5") {
        if target_feature
            .split(',')
            .any(|feature| feature == "crt-static")
        {
            println!("cargo:rustc-link-arg=/NODEFAULTLIB:LIBVCRUNTIME");
            println!("cargo:rustc-link-arg=/NODEFAULTLIB:LIBUCRT");
            println!("cargo:rustc-link-lib=static:-bundle=libucrt");
            println!("cargo:rustc-link-lib=static:-bundle=libvcruntime");
        } else {
            println!("cargo:rustc-link-arg=/NODEFAULTLIB:VCRUNTIME");
            println!("cargo:rustc-link-arg=/NODEFAULTLIB:UCRT");
            println!("cargo:rustc-link-lib=static:-bundle=ucrt");
            println!("cargo:rustc-link-lib=static:-bundle=vcruntime");
        }
    }

    // COFF objects must reach the linker directly, not be bundled as archives into rlibs.
    #[cfg(all(feature = "yy-thunks", feature = "xp"))]
    println!("cargo:rustc-link-lib=static:-bundle,+verbatim=YY_Thunks_for_WinXP.obj");

    #[cfg(all(feature = "yy-thunks", feature = "vista"))]
    println!("cargo:rustc-link-lib=static:-bundle,+verbatim=YY_Thunks_for_Vista.obj");

    #[cfg(all(feature = "yy-thunks", feature = "win7"))]
    println!("cargo:rustc-link-lib=static:-bundle,+verbatim=YY_Thunks_for_Win7.obj");

    #[cfg(feature = "win8")]
    {
        #[cfg(feature = "vc-ltl5")]
        println!("cargo:rustc-link-lib=static:+verbatim=vccorlib140.patch.lib");
        #[cfg(feature = "yy-thunks")]
        println!("cargo:rustc-link-lib=static:-bundle,+verbatim=YY_Thunks_for_Win8.obj");
    }

    #[cfg(feature = "win10")]
    {
        #[cfg(feature = "vc-ltl5")]
        println!("cargo:rustc-link-lib=static:+verbatim=vccorlib140.patch.lib");
        #[cfg(feature = "yy-thunks")]
        println!("cargo:rustc-link-lib=static:-bundle,+verbatim=YY_Thunks_for_Win10.0.10240.obj");
    }

    if cfg!(not(feature = "hidden-build-warning")) {
        #[cfg(feature = "xp")]
        {
            #[cfg(feature = "yy-thunks")]
            println!("cargo:warning=Using YY-Thunks for Windows XP");

            #[cfg(feature = "vc-ltl5")]
            println!("cargo:warning=Using VC-LTL5 for Windows XP");
        }

        #[cfg(feature = "vista")]
        {
            #[cfg(feature = "yy-thunks")]
            println!("cargo:warning=Using YY-Thunks for Windows Vista");

            #[cfg(feature = "vc-ltl5")]
            println!("cargo:warning=Using VC-LTL5 for Windows Vista");
        }

        #[cfg(feature = "win7")]
        {
            #[cfg(feature = "yy-thunks")]
            println!("cargo:warning=Using YY-Thunks for Windows 7");

            #[cfg(feature = "vc-ltl5")]
            println!("cargo:warning=Using VC-LTL5 for Windows 7");
        }

        #[cfg(feature = "win8")]
        {
            #[cfg(feature = "yy-thunks")]
            println!("cargo:warning=Using YY-Thunks for Windows 8");

            #[cfg(feature = "vc-ltl5")]
            println!("cargo:warning=Using VC-LTL5 for Windows 8");
        }

        #[cfg(feature = "win10")]
        {
            #[cfg(feature = "yy-thunks")]
            println!("cargo:warning=Using YY-Thunks for Windows 10");

            #[cfg(feature = "vc-ltl5")]
            println!("cargo:warning=Using VC-LTL5 for Windows 10");
        }
    }
}
