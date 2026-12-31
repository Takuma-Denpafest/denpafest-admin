fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut files = Vec::new();
    let root = std::path::Path::new("../proto");
    collect(root, root, &mut files)?;
    files.sort();
    println!("cargo::rerun-if-changed=../proto");

    // bufは今いるディレクトリの buf.yaml を読む。
    std::env::set_current_dir(root)?;
    connectrpc_build::Config::new()
        .use_buf()
        .files(&files)
        .include_file("_connectrpc.rs")
        // 各RPCに書いた権限（options.proto）を、起動時に読む。
        .emit_descriptor_set("descriptor.bin")
        .emit_rerun_directives(false)
        .compile()?;
    Ok(())
}

fn collect(
    root: &std::path::Path,
    dir: &std::path::Path,
    files: &mut Vec<std::path::PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, files)?;
        } else if path.extension().is_some_and(|e| e == "proto") {
            files.push(path.strip_prefix(root)?.to_path_buf());
        }
    }
    Ok(())
}
