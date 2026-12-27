fn main() {
    const LITERAL_UI_BUILD_PATH: &str = "../ui/build";
    println!("cargo::rerun-if-changed=build.rs");

    let ui_build_path = std::path::Path::new(LITERAL_UI_BUILD_PATH);
    if !ui_build_path.exists() {
        println!(
            "cargo::error=Failed to build because {} does not exist.",
            LITERAL_UI_BUILD_PATH
        );
        println!("cargo::error=Run `pnpm build` inside the `ui` directory first.");
        std::process::exit(1);
    }
}
