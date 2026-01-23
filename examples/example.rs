use std::ffi::CStr;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use canon_remote_shutter::{CameraSettingProperty, Capacity, Eds, EdsResult, ObjectEvent, SaveTo};

fn main() -> EdsResult<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .init();

    let eds = Eds::new().expect("Failed to initialize SDK");

    let camera_list = eds.get_camera_list()?;
    let camera_count = camera_list.count()?;

    tracing::info!("Number of cameras: {}", camera_count);

    if camera_count == 0 {
        tracing::error!("No cameras found!");
        return Ok(());
    }

    let mut camera = camera_list.get_camera(0)?;

    let camera_name: String = camera.get_property(CameraSettingProperty::ProductName, 0)?;
    tracing::info!("Camera name: {}", camera_name);

    // open session with camera
    camera.open_session()?;
    tracing::info!("Session opened");

    // set property CameraSettingPropert::SaveTo to SaveTo::Host, this tells the camera to send images to us (and trigger the events)
    camera.set_property_data(CameraSettingProperty::SaveTo, 0, SaveTo::Host as u32)?;
    tracing::info!("Set save target to Host");

    // the the camera that if we have some plenty storages available for use
    camera.set_capacity(Capacity {
        number_of_free_clusters: 0x7FFFFFFF,
        bytes_per_sector: 0x1000,
        reset: true,
    })?;
    tracing::info!("Set capacity");

    std::fs::create_dir_all("./downloads").ok();

    // a flag to track when the download is complete
    let download_complete = Arc::new(AtomicBool::new(false));

    // need to clone, since original obj can't be moved inside a closure
    let download_complete_clone = download_complete.clone();

    camera.set_object_event_handler(ObjectEvent::All, move |event, item| {
        tracing::info!("Object event received: {:?}", event);

        match event {
            ObjectEvent::DirItemRequestTransfer => {
                match item.get_info() {
                    Ok(info) => {
                        let filename = unsafe {
                            CStr::from_ptr(info.szFileName.as_ptr())
                                .to_string_lossy()
                                .into_owned()
                        };
                        tracing::info!("Downloading: {} ({} bytes)", filename, info.size);
                        let save_path = format!("./downloads/{}", filename);
                        match item.download_to_file(&save_path) {
                            Ok(_) => {
                                tracing::info!("File saved to: {}", save_path);
                            }
                            Err(e) => {
                                tracing::error!("Download failed: {:?}", e);
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("Failed to get item info: {:?}", e);
                    }
                }
                download_complete_clone.store(true, Ordering::SeqCst);
            }
            _ => {
                tracing::warn!("Unhandled object event received: {:?}", event);
            }
        }
    })?;
    tracing::info!("Object event handler set");

    tracing::info!("Taking picture...");
    camera.take_picture()?;

    tracing::info!("Waiting for image transfer...");
    let timeout = std::time::Duration::from_secs(30);
    let start = std::time::Instant::now();

    while !download_complete.load(Ordering::SeqCst) {
        if start.elapsed() > timeout {
            tracing::error!("Timeout waiting for image!");
            break;
        }

        // need to get the event periodically
        eds.get_event()?;
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    tracing::info!("Done!");

    camera.close_session()?;
    tracing::info!("Session closed");

    Ok(())
}
