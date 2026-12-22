use std::{fs, path::Path};

fn main() {
    // Keep source checkouts buildable even before branded artwork is added.
    // The ICO embeds the same valid PNG so Windows resource generation works too.
    const PNG: &[u8] = &[
        137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,
        31,21,196,137,0,0,0,13,73,68,65,84,120,218,99,144,211,48,255,15,0,2,98,1,125,
        1,196,121,47,0,0,0,0,73,69,78,68,174,66,96,130
    ];
    const ICO: &[u8] = &[
        0,0,1,0,1,0,1,1,0,0,1,0,32,0,70,0,0,0,22,0,0,0,
        137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,
        31,21,196,137,0,0,0,13,73,68,65,84,120,218,99,144,211,48,255,15,0,2,98,1,125,
        1,196,121,47,0,0,0,0,73,69,78,68,174,66,96,130
    ];

    let icons = Path::new("icons");
    fs::create_dir_all(icons).expect("create Tauri icon directory");
    let png = icons.join("icon.png");
    let ico = icons.join("icon.ico");
    if !png.exists() {
        fs::write(png, PNG).expect("write fallback PNG icon");
    }
    if !ico.exists() {
        fs::write(ico, ICO).expect("write fallback Windows icon");
    }

    println!("cargo:rerun-if-changed=build.rs");
    tauri_build::build()
}
