fn main() -> Result<(), Box<dyn std::error::Error>> {
    let proto_root = "proto";

    // отслеживать изменения
    println!("cargo:rerun-if-changed={proto_root}");

    // собрать список файлов
    let protos = collect_protos(proto_root);

    // компиляция .proto в Rust
    tonic_prost_build::configure()
        .build_server(true)
        // .build_client(true)
        .compile_protos(&protos, &[proto_root.to_string()])?;

    Ok(())
}

fn collect_protos(dir: &str) -> Vec<String> {
    let mut files = Vec::new();
    collect(dir, &mut files);
    files
}

fn collect(path: &str, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.is_dir() {
            collect(path.to_str().unwrap(), out);
        } else if let Some(ext) = path.extension() {
            if ext == "proto" {
                out.push(path.to_str().unwrap().to_string());
            }
        }
    }
}
