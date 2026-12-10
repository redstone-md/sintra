//! Generates the Riva ASR client (and the server trait the tests mock) from
//! the vendored protos, with the protoc shipped by `protoc-bin-vendored`, so
//! no system protobuf compiler is needed. The protos come from
//! github.com/nvidia-riva/common (MIT, see proto/LICENSE) at commit
//! 268890b7286031a6d4950e34f7ce13ed0d4ce621.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = tonic_prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path()?);
    tonic_prost_build::configure()
        .build_client(true)
        .build_server(true)
        .build_transport(false)
        .compile_with_config(config, &["proto/riva/proto/riva_asr.proto"], &["proto"])?;
    Ok(())
}
