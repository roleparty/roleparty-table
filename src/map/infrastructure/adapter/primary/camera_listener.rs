use std::sync::Arc;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::transport::{Connection, Server, TransportError};

use crate::map::domain::model::Camera;
use crate::map::domain::port::primary::FollowCamera;

pub async fn listen_for_cameras(server: Server, follow_camera: Arc<dyn FollowCamera>) {
    loop {
        match server.accept().await {
            Ok(connection) => {
                tokio::spawn(follow(connection, follow_camera.clone()));
            }
            Err(TransportError::Closed) => return,
            Err(error) => eprintln!("Connection failed: {error}"),
        }
    }
}

async fn follow(connection: Connection, follow_camera: Arc<dyn FollowCamera>) {
    while let Ok(message) = connection.recv_latest::<CameraMessage>().await {
        follow_camera.invoke(Camera { x: message.x, y: message.y, zoom: message.zoom });
    }
}
