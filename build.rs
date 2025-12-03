use dbc_codegen::{Config, FeatureConfig};
use std::fs::write;
use std::{env::var, path::PathBuf};

fn main() {
    let dbc_path = "STM_BUS.dbc";
    let dbc_file = std::fs::read_to_string(dbc_path).unwrap();
    println!("cargo:rerun-if-changed={dbc_path}");
    let config = Config::builder()
        .dbc_name("example.dbc")
        .dbc_content(&dbc_file)
        .allow_dead_code(true)
        .check_ranges(FeatureConfig::Always)
        .build();

    let mut out = Vec::new();
    dbc_codegen::codegen(config, &mut out).expect("dbc-codegen failed");
    write(
        PathBuf::from(var("OUT_DIR").unwrap()).join("messages.rs"),
        String::from_utf8(out).unwrap(),
    )
    .unwrap();
}
