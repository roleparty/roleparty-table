use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;

use roleparty_contract_screen_table::transport::{Connection, Identity, Server, TransportError};
use roleparty_contract_screen_table::{Camera, PORT, PROTOCOL};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = TableWindow::new()?;
    if let Some(path) = std::env::args_os().nth(1) {
        window.set_map(slint::Image::load_from_path(Path::new(&path))?);
    }

    let identity = Identity::generate()?;
    println!("Fingerprint: {}", identity.fingerprint());
    let runtime = tokio::runtime::Runtime::new()?;
    let _runtime = runtime.enter();
    let server = Server::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, PORT)), &identity, PROTOCOL)?;
    runtime.spawn(accept(server, window.as_weak()));

    window.run()?;
    Ok(())
}

async fn accept(server: Server, window: slint::Weak<TableWindow>) {
    loop {
        match server.accept().await {
            Ok(connection) => {
                tokio::spawn(follow(connection, window.clone()));
            }
            Err(TransportError::Closed) => return,
            Err(error) => eprintln!("Connection failed: {error}"),
        }
    }
}

async fn follow(connection: Connection, window: slint::Weak<TableWindow>) {
    while let Ok(camera) = connection.recv_latest::<Camera>().await {
        let applied = window.upgrade_in_event_loop(move |window| {
            window.set_camera_x(camera.x);
            window.set_camera_y(camera.y);
            window.set_zoom(camera.zoom);
        });
        if applied.is_err() {
            return;
        }
    }
}
