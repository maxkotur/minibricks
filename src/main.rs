use std::path::{Path, PathBuf};

fn create_catalog(path: &Path) {
    println!("Creating catalog under: {}", path.display());
}

fn create_tables_dir(path: &Path) {
    println!("Creating tables directory under: {}", path.display());
}

fn main() {
    let warehouse_path = PathBuf::from("./warehouse");

    create_catalog(&warehouse_path);
    create_tables_dir(&warehouse_path);

    println!("Main still owns: {}", warehouse_path.display());
}