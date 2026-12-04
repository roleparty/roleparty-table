mod map;
mod pairing;

use std::path::Path;

use map::infrastructure::{load_map_module, serve_cameras};
use pairing::infrastructure::{load_pairing_module, prepare_table};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = TableWindow::new()?;
    if let Some(path) = std::env::args_os().nth(1) {
        window.set_map(slint::Image::load_from_path(Path::new(&path))?);
    }

    let pairing = load_pairing_module()?;
    let identity = prepare_table(&pairing)?;
    let module = load_map_module(&window);
    let runtime = tokio::runtime::Runtime::new()?;
    serve_cameras(&runtime, module, &identity)?;

    window.run()?;
    Ok(())
}
