use std::sync::OnceLock;

use crate::{
    CameraList,
    internals::{EdsCameraListRef, EdsGetCameraList},
    types::{EdsError, EdsErrorType, EdsResult},
};

pub struct Eds {
    _private: (),
}

impl Eds {
    /// Initialize the EDSDK. This can only be called once.
    /// Subsequent calls will return an error if the SDK is already initialized.
    pub fn new() -> EdsResult<Eds> {
        static INIT_RESULT: OnceLock<Result<(), EdsError>> = OnceLock::new();

        let result = INIT_RESULT.get_or_init(|| {
            let err = unsafe {
                tracing::debug!("Initializing EDSDK");
                crate::internals::EdsInitializeSDK()
            };
            if err == EdsErrorType::ErrOk.into() {
                tracing::debug!("EDSDK initialized successfully");
                Ok(())
            } else {
                tracing::error!("Failed to initialize EDSDK: {:#?}", err);
                Err(EdsError::from(err))
            }
        });

        match result {
            Ok(()) => Ok(Eds { _private: () }),
            Err(e) => Err(*e),
        }
    }

    pub fn get_camera_list(&self) -> EdsResult<CameraList> {
        let result = unsafe {
            let mut hdl = EdsCameraListRef::default();
            let err = EdsGetCameraList(&mut hdl);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            CameraList::new(hdl)
        };
        Ok(result)
    }
}

impl Drop for Eds {
    fn drop(&mut self) {
        // NOTE: EdsTermineSDK should be called once
        // but since the "Eds" itself is a singleton, this is considered self
        unsafe {
            tracing::debug!("Terminating EDSDK");
            crate::internals::EdsTerminateSDK();
        }
    }
}
