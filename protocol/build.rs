fn main() {
    let protoc =
        protoc_bin_vendored::protoc_bin_path().expect("Failed to locate vendored protoc binary");
    // SAFETY: set_var in build.rs is safe because build scripts are single-threaded
    // and isolated from the main program.
    unsafe { std::env::set_var("PROTOC", protoc.to_string_lossy().as_ref()) };

    prost_build::Config::new()
        .compile_protos(&["proto/chat.proto", "proto/server.proto"], &["proto"])
        .expect("Failed to compile protobuf definitions");
}
