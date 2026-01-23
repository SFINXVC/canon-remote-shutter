use std::ffi::CStr;

use crate::{
    CameraCommand, CameraProperty, CameraStatusCommand, Capacity, DirectoryItem, EdsError,
    EdsErrorType, EdsResult, EdsTypedProperty, EvfImage, FlashRef, FramePoint, ObjectEvent,
    PropertyEvent, StateEvent,
    internals::{
        EdsBaseRef, EdsCloseSession, EdsCreateFlashSettingRef, EdsCreateFolder, EdsDeviceInfo,
        EdsDownloadEvfImage, EdsGetChildAtIndex, EdsGetChildCount, EdsGetDeviceInfo,
        EdsObjectEventHandler, EdsOpenSession, EdsPoint, EdsPropertyEventHandler, EdsSendCommand,
        EdsSendStatusCommand, EdsSetCameraStateEventHandler, EdsSetCapacity, EdsSetFramePoint,
        EdsSetObjectEventHandler, EdsSetPropertyData, EdsSetPropertyEventHandler,
        EdsStateEventHandler, EdsVoid,
    },
};

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub port_name: String,
    pub device_description: String,
    pub device_sub_type: u32,
}

type PropertyEventCallback = Box<dyn Fn(PropertyEvent, u32, u32) + Send + 'static>;
type ObjectEventCallback = Box<dyn Fn(ObjectEvent, DirectoryItem) + Send + 'static>;
type StateEventCallback = Box<dyn Fn(StateEvent, u32) + Send + 'static>;

pub struct Camera {
    pub(crate) handle: crate::internals::EdsCameraRef,
    property_event_handler: Option<PropertyEventCallback>,
    object_event_handler: Option<ObjectEventCallback>,
    state_event_handler: Option<StateEventCallback>,
}

impl std::fmt::Debug for Camera {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Camera")
            .field("handle", &self.handle)
            .field(
                "property_event_handler",
                &self.property_event_handler.is_some(),
            )
            .field("object_event_handler", &self.object_event_handler.is_some())
            .field("state_event_handler", &self.state_event_handler.is_some())
            .finish()
    }
}

unsafe extern "C" fn global_property_event_handler(
    event: u32,
    property_id: u32,
    param: u32,
    context: *mut EdsVoid,
) -> u32 {
    if context.is_null() {
        return EdsErrorType::ErrOk.into();
    }

    let callback = unsafe { &*(context as *const PropertyEventCallback) };
    if let Ok(evt) = PropertyEvent::try_from(event) {
        callback(evt, property_id, param);
    }
    EdsErrorType::ErrOk.into()
}

unsafe extern "C" fn global_object_event_handler(
    event: u32,
    object_ref: EdsBaseRef,
    context: *mut EdsVoid,
) -> u32 {
    if context.is_null() {
        return EdsErrorType::ErrOk.into();
    }

    let callback = unsafe { &*(context as *const ObjectEventCallback) };
    if let Ok(evt) = ObjectEvent::try_from(event) {
        let item = DirectoryItem::new(object_ref);
        callback(evt, item);
    }
    EdsErrorType::ErrOk.into()
}

unsafe extern "C" fn global_state_event_handler(
    event: u32,
    event_data: u32,
    context: *mut EdsVoid,
) -> u32 {
    if context.is_null() {
        return EdsErrorType::ErrOk.into();
    }

    let callback = unsafe { &*(context as *const StateEventCallback) };
    if let Ok(evt) = StateEvent::try_from(event) {
        callback(evt, event_data);
    }
    EdsErrorType::ErrOk.into()
}

impl Drop for Camera {
    fn drop(&mut self) {
        let _ = self.clear_object_event_handler();
        let _ = self.clear_property_event_handler();
        let _ = self.clear_state_event_handler();

        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl Camera {
    pub fn new(handle: crate::internals::EdsCameraRef) -> Self {
        Self {
            handle,
            property_event_handler: None,
            object_event_handler: None,
            state_event_handler: None,
        }
    }

    pub fn as_raw(&self) -> crate::internals::EdsCameraRef {
        self.handle
    }

    /// Sets a property value on the camera.
    ///
    /// # Example
    /// ```no_run
    /// use canon_remote_shutter::{CameraSettingProperty, SaveTo};
    /// camera.set_property_data(CameraSettingProperty::SaveTo, 0, SaveTo::Host)?;
    /// ```
    pub fn set_property_data<T>(
        &self,
        property: impl CameraProperty,
        param: i32,
        value: T,
    ) -> EdsResult<()> {
        unsafe {
            let err = EdsSetPropertyData(
                self.handle,
                property.to_u32(),
                param,
                std::mem::size_of::<T>() as u32,
                &value as *const T as *const EdsVoid,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn set_property_event_handler<F>(
        &mut self,
        event: PropertyEvent,
        callback: F,
    ) -> EdsResult<()>
    where
        F: Fn(PropertyEvent, u32, u32) + Send + 'static,
    {
        self.property_event_handler = Some(Box::new(callback));

        let context = self.property_event_handler.as_ref().unwrap().as_ref()
            as *const dyn Fn(PropertyEvent, u32, u32)
            as *mut std::ffi::c_void;

        unsafe {
            let err = EdsSetPropertyEventHandler(
                self.handle,
                event.into(),
                Some(global_property_event_handler),
                context,
            );
            if err != EdsErrorType::ErrOk.into() {
                self.property_event_handler = None;
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn set_object_event_handler<F>(&mut self, event: ObjectEvent, callback: F) -> EdsResult<()>
    where
        F: Fn(ObjectEvent, DirectoryItem) + Send + 'static,
    {
        self.object_event_handler = Some(Box::new(callback));

        let context = self.object_event_handler.as_ref().unwrap().as_ref()
            as *const dyn Fn(ObjectEvent, DirectoryItem)
            as *mut std::ffi::c_void;

        unsafe {
            let err = EdsSetObjectEventHandler(
                self.handle,
                event.into(),
                Some(global_object_event_handler),
                context,
            );
            if err != EdsErrorType::ErrOk.into() {
                self.object_event_handler = None;
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn set_state_event_handler<F>(&mut self, event: StateEvent, callback: F) -> EdsResult<()>
    where
        F: Fn(StateEvent, u32) + Send + 'static,
    {
        self.state_event_handler = Some(Box::new(callback));

        let context = self.state_event_handler.as_ref().unwrap().as_ref()
            as *const dyn Fn(StateEvent, u32) as *mut std::ffi::c_void;

        unsafe {
            let err = EdsSetCameraStateEventHandler(
                self.handle,
                event.into(),
                Some(global_state_event_handler),
                context,
            );
            if err != EdsErrorType::ErrOk.into() {
                self.state_event_handler = None;
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn clear_object_event_handler(&mut self) -> EdsResult<()> {
        unsafe {
            let err = EdsSetObjectEventHandler(
                self.handle,
                ObjectEvent::All.into(),
                None,
                std::ptr::null_mut(),
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        self.object_event_handler = None;
        Ok(())
    }

    pub fn clear_property_event_handler(&mut self) -> EdsResult<()> {
        unsafe {
            let err = EdsSetPropertyEventHandler(
                self.handle,
                PropertyEvent::All.into(),
                None,
                std::ptr::null_mut(),
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        self.property_event_handler = None;
        Ok(())
    }

    pub fn clear_state_event_handler(&mut self) -> EdsResult<()> {
        unsafe {
            let err = EdsSetCameraStateEventHandler(
                self.handle,
                StateEvent::All.into(),
                None,
                std::ptr::null_mut(),
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        self.state_event_handler = None;
        Ok(())
    }

    pub fn get_device_info(&self) -> EdsResult<DeviceInfo> {
        unsafe {
            let mut device_info = EdsDeviceInfo::default();
            let err = EdsGetDeviceInfo(self.handle, &mut device_info);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }

            let port_name = CStr::from_ptr(device_info.szPortName.as_ptr())
                .to_string_lossy()
                .into_owned();
            let device_description = CStr::from_ptr(device_info.szDeviceDescription.as_ptr())
                .to_string_lossy()
                .into_owned();

            Ok(DeviceInfo {
                port_name,
                device_description,
                device_sub_type: device_info.deviceSubType,
            })
        }
    }

    pub fn open_session(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsOpenSession(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn close_session(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsCloseSession(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn send_command(&self, command: CameraCommand, param: i32) -> EdsResult<()> {
        unsafe {
            let err = EdsSendCommand(self.handle, command.into(), param);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn send_status_command(&self, command: CameraStatusCommand, param: i32) -> EdsResult<()> {
        unsafe {
            let err = EdsSendStatusCommand(self.handle, command.into(), param);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn set_capacity(&self, capacity: Capacity) -> EdsResult<()> {
        unsafe {
            let err = EdsSetCapacity(self.handle, capacity.into());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn create_folder(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsCreateFolder(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn create_flash_setting_ref(&self) -> EdsResult<FlashRef> {
        unsafe {
            let mut flash_ref = std::ptr::null_mut();
            let err = EdsCreateFlashSettingRef(self.handle, &mut flash_ref);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(FlashRef::new(flash_ref))
        }
    }

    pub fn download_evf_image(&self, evf_image: &EvfImage) -> EdsResult<()> {
        unsafe {
            let err = EdsDownloadEvfImage(self.handle, evf_image.as_raw());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn set_frame_point(&self, point: FramePoint, lock_af_frame: bool) -> EdsResult<()> {
        unsafe {
            let eds_point = EdsPoint {
                x: point.x,
                y: point.y,
            };
            let err = EdsSetFramePoint(self.handle, eds_point, lock_af_frame);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        };
        Ok(())
    }

    pub fn get_property<T: EdsTypedProperty>(
        &self,
        property: impl CameraProperty,
        param: i32,
    ) -> EdsResult<T> {
        unsafe { T::from_property(self.handle, property.to_u32(), param) }
    }

    pub fn take_picture(&self) -> EdsResult<()> {
        self.send_command(CameraCommand::TakePicture, 0)
    }
}

#[derive(Debug)]
pub struct CameraList {
    pub(crate) handle: crate::internals::EdsCameraListRef,
}

impl Drop for CameraList {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl CameraList {
    pub fn new(handle: crate::internals::EdsCameraListRef) -> Self {
        Self { handle }
    }

    pub fn as_raw(&self) -> crate::internals::EdsCameraListRef {
        self.handle
    }

    pub fn count(&self) -> EdsResult<u32> {
        let result = unsafe {
            let mut count = 0;
            let err = EdsGetChildCount(self.handle, &mut count);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            count
        };
        Ok(result)
    }

    pub fn get_camera(&self, index: u32) -> EdsResult<Camera> {
        let result = unsafe {
            let mut handle = crate::internals::EdsCameraRef::default();
            let err = EdsGetChildAtIndex(
                self.handle,
                index.try_into().unwrap_or_else(|_| {
                    tracing::error!(
                        "Failed to convert index to i32 while trying to get camera at index {}",
                        index
                    );
                    0
                }),
                &mut handle,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Camera::new(handle)
        };
        Ok(result)
    }
}
