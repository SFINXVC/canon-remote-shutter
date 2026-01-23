use std::path::Path;

use crate::{
    EdsError, EdsErrorType, EdsResult, FileCreateDisposition, SeekOrigin, StreamAccess,
    internals::{
        EdsCreateFileStream, EdsCreateMemoryStream, EdsGetLength, EdsGetPointer, EdsGetPosition,
        EdsRead, EdsSeek, EdsVoid, EdsWrite,
    },
};

#[derive(Debug)]
pub struct Stream {
    pub(crate) handle: crate::internals::EdsStreamRef,
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl Stream {
    pub fn new(handle: crate::internals::EdsStreamRef) -> Self {
        Self { handle }
    }

    pub fn as_raw(&self) -> crate::internals::EdsStreamRef {
        self.handle
    }

    pub fn create_file<P: AsRef<Path>>(
        path: P,
        disposition: FileCreateDisposition,
        access: StreamAccess,
    ) -> EdsResult<Self> {
        let path_str = path.as_ref().to_string_lossy();
        let c_path = std::ffi::CString::new(path_str.as_ref())
            .map_err(|_| EdsError::Known(EdsErrorType::InvalidParameter))?;

        unsafe {
            let mut handle: crate::internals::EdsStreamRef = std::ptr::null_mut();
            let err = EdsCreateFileStream(
                c_path.as_ptr(),
                disposition.into(),
                access.into(),
                &mut handle,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(Stream::new(handle))
        }
    }

    pub fn create_memory(buffer_size: u64) -> EdsResult<Self> {
        unsafe {
            let mut handle: crate::internals::EdsStreamRef = std::ptr::null_mut();
            let err = EdsCreateMemoryStream(buffer_size, &mut handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(Stream::new(handle))
        }
    }

    pub fn len(&self) -> EdsResult<u64> {
        unsafe {
            let mut len = 0;
            let err = EdsGetLength(self.handle, &mut len);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(len)
        }
    }

    pub fn is_empty(&self) -> EdsResult<bool> {
        Ok(self.len()? == 0)
    }

    pub fn position(&self) -> EdsResult<u64> {
        unsafe {
            let mut position = 0;
            let err = EdsGetPosition(self.handle, &mut position);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(position)
        }
    }

    pub fn seek(&self, offset: i64, origin: SeekOrigin) -> EdsResult<()> {
        unsafe {
            let err = EdsSeek(self.handle, offset, origin.into());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn read(&self, buffer: &mut [u8]) -> EdsResult<u64> {
        unsafe {
            let mut read_size = 0;
            let err = EdsRead(
                self.handle,
                buffer.len() as u64,
                buffer.as_mut_ptr() as *mut EdsVoid,
                &mut read_size,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(read_size)
        }
    }

    pub fn write(&self, buffer: &[u8]) -> EdsResult<u64> {
        unsafe {
            let mut written_size = 0;
            let err = EdsWrite(
                self.handle,
                buffer.len() as u64,
                buffer.as_ptr() as *const EdsVoid,
                &mut written_size,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(written_size)
        }
    }

    pub fn as_ptr(&self) -> EdsResult<*mut u8> {
        unsafe {
            let mut ptr: *mut EdsVoid = std::ptr::null_mut();
            let err = EdsGetPointer(self.handle, &mut ptr);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(ptr as *mut u8)
        }
    }

    pub fn read_all(&self) -> EdsResult<Vec<u8>> {
        let len = self.len()? as usize;
        self.seek(0, SeekOrigin::Begin)?;

        let mut buffer = vec![0u8; len];
        self.read(&mut buffer)?;
        Ok(buffer)
    }
}
