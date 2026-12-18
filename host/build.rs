fn main() {
    const LITERAL_UI_PATH: &str = "../ui/build";
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={}", LITERAL_UI_PATH);

    let ui_path = std::path::Path::new(LITERAL_UI_PATH);
    if !ui_path.exists() {
        println!("cargo::error=Failed to build because ../ui/build does not exist.");
        println!("cargo::error=Run `npm run build` inside the `ui` directory first.");
        std::process::exit(1);
    }
}
