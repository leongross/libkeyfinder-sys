use std::env;
use std::path::PathBuf;

const PATH_LIB_KEYFINDER: &str = "./vendor";

fn main() {
    let libkeyfinder_path = PathBuf::from(PATH_LIB_KEYFINDER)
        .canonicalize()
        .expect("cannot build path");

    let headers_path = PathBuf::from("./wrapper.h");
    let headers_path_str = headers_path
        .to_str()
        .expect("could not find wrapper header");

    cc::Build::new()
        .cpp(true)
        .std("c++11")
        .include(&libkeyfinder_path)
        .file(libkeyfinder_path.join("src/audiodata.cpp"))
        .file(libkeyfinder_path.join("src/chromagram.cpp"))
        .file(libkeyfinder_path.join("src/chromatransform.cpp"))
        .file(libkeyfinder_path.join("src/chromatransformfactory.cpp"))
        .file(libkeyfinder_path.join("src/fftadapter.cpp"))
        .file(libkeyfinder_path.join("src/keyclassifier.cpp"))
        .file(libkeyfinder_path.join("src/keyfinder.cpp"))
        .file(libkeyfinder_path.join("src/lowpassfilter.cpp"))
        .file(libkeyfinder_path.join("src/lowpassfilterfactory.cpp"))
        .file(libkeyfinder_path.join("src/spectrumanalyser.cpp"))
        .file(libkeyfinder_path.join("src/temporalwindowfactory.cpp"))
        .file(libkeyfinder_path.join("src/toneprofiles.cpp"))
        .file(libkeyfinder_path.join("src/windowfunctions.cpp"))
        .file(libkeyfinder_path.join("src/workspace.cpp"))
        .file(libkeyfinder_path.join("src/constants.cpp"))
        .compile("keyfinder");

    // Link against libkeyfinder's dependencies
    println!("cargo:rustc-link-lib=fftw3");
    println!("cargo:rustc-link-lib=stdc++");

    let bindings = bindgen::Builder::default()
        .header(headers_path_str)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Enable C++ mode for bindgen
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++11")
        // Point to the C++ standard library headers
        .clang_arg("-I/usr/include/c++/15")
        .clang_arg("-I/usr/include/c++/15/x86_64-redhat-linux")
        // Only generate bindings for KeyFinder namespace
        .allowlist_type("KeyFinder::.*")
        .allowlist_function("KeyFinder::.*")
        // Also need fftw types if they're used
        .allowlist_type("fftw.*")
        // Make std:: types opaque (don't generate full bindings)
        .opaque_type("std::.*")
        // Enable C++ namespace handling
        .enable_cxx_namespaces()
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs");
    bindings
        .write_to_file(out_path)
        .expect("Couldn't write bindings!");
}
