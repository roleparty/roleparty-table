mod map;
mod pairing;

use map::infrastructure::{load_map_module, serve_screens};
use pairing::infrastructure::{load_pairing_module, prepare_table};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = TableWindow::new()?;
    let pairing = load_pairing_module()?;
    let identity = prepare_table(&pairing)?;
    let module = load_map_module(&window);
    let runtime = tokio::runtime::Runtime::new()?;
    serve_screens(&runtime, module, &identity)?;

    window.run()?;
    Ok(())
}
