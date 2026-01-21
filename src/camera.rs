use crate::{
    CameraCommand, CameraProperty, EdsError, EdsErrorType, EdsResult, EdsTypedProperty,
    internals::{
        EdsGetChildAtIndex, EdsGetChildCount, EdsGetPropertyData, EdsOpenSession, EdsSendCommand,
    },
};

pub struct Camera {
    pub(crate) handle: crate::internals::EdsCameraRef,
}

impl Drop for Camera {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl Camera {
    pub fn new(handle: crate::internals::EdsCameraRef) -> Self {
        Self { handle }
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

    pub fn send_command(&self, command: CameraCommand, param: i32) -> EdsResult<()> {
        unsafe {
            let err = EdsSendCommand(self.handle, command.into(), param);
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
