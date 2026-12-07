use std::sync::Arc;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::Map as MapMessage;
use roleparty_contract_screen_table::transport::{Connection, Server, TransportError};

use crate::map::domain::model::Camera;
use crate::map::domain::model::Map;
use crate::map::domain::port::primary::FollowCamera;
use crate::map::domain::port::primary::ShowMap;

pub async fn listen_to_screens(server: Server, follow_camera: Arc<dyn FollowCamera>, show_map: Arc<dyn ShowMap>) {
    loop {
        match server.accept().await {
            Ok(connection) => {
                tokio::spawn(serve(connection, follow_camera.clone(), show_map.clone()));
            }
            Err(TransportError::Closed) => return,
            Err(error) => eprintln!("Connection failed: {error}"),
        }
    }
}

async fn serve(connection: Connection, follow_camera: Arc<dyn FollowCamera>, show_map: Arc<dyn ShowMap>) {
    tokio::join!(follow_cameras(&connection, follow_camera), show_maps(&connection, show_map));
}

async fn follow_cameras(connection: &Connection, follow_camera: Arc<dyn FollowCamera>) {
    while let Ok(message) = connection.recv_latest::<CameraMessage>().await {
        follow_camera.invoke(Camera { x: message.x, y: message.y, zoom: message.zoom });
    }
}

async fn show_maps(connection: &Connection, show_map: Arc<dyn ShowMap>) {
    while let Ok(mut stream) = connection.accept_stream().await {
        match stream.recv::<MapMessage>().await {
            Ok(map) => show_map.invoke(Map { content: map.content }),
            Err(error) => eprintln!("{error}"),
        }
    }
}
