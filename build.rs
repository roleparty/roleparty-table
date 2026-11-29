use std::collections::HashMap;

fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_edition((1, 19))
        .with_library_paths(HashMap::from([("roleparty-table-display".to_string(), roleparty_table_display::ui_path())]));
    slint_build::compile_with_config("ui/table.slint", config).unwrap();
}
