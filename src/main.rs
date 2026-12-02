mod map;

use std::path::Path;

use map::infrastructure::{load_map_module, serve_cameras};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = TableWindow::new()?;
    if let Some(path) = std::env::args_os().nth(1) {
        window.set_map(slint::Image::load_from_path(Path::new(&path))?);
    }

    let module = load_map_module(&window);
    let runtime = tokio::runtime::Runtime::new()?;
    let _advertisement = serve_cameras(&runtime, module)?;

    window.run()?;
    Ok(())
}
