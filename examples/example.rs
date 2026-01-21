use canon_remote_shutter::{CameraCommand, CameraSettingProperty, Eds};

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .init();

    let Ok(eds) = Eds::new() else {
        eprintln!("An error occurred while trying to initialize SDK");
        return;
    };

    let camera_list = eds.get_camera_list().unwrap();

    let camera_count = camera_list.count().unwrap();

    tracing::info!("Number of cameras: {}", camera_count);

    let camera = camera_list.get_camera(0).unwrap();

    let camera_name = camera.get_property::<String>(CameraSettingProperty::ProductName, 0).unwrap();

    tracing::info!("Camera name: {}", camera_name);

    camera.send_command(CameraCommand::TakePicture, 0).unwrap();
}
