use std::path::Path;

use crate::{
    EdsError, EdsErrorType, EdsResult, FileCreateDisposition, Stream, StreamAccess,
    internals::{
        EdsDeleteDirectoryItem, EdsDirectoryItemInfo, EdsDownload, EdsDownloadCancel,
        EdsDownloadComplete, EdsDownloadThumbnail, EdsFileAttributes, EdsGetAttribute,
        EdsGetDirectoryItemInfo, EdsSetAttribute, EdsSetMetaImage, EdsVoid,
    },
};

pub type DirectoryItemInfo = EdsDirectoryItemInfo;
pub type FileAttributes = EdsFileAttributes;

#[derive(Debug)]
pub struct DirectoryItem {
    pub(crate) handle: crate::internals::EdsDirectoryItemRef,
}

impl Drop for DirectoryItem {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl DirectoryItem {
    pub fn new(handle: crate::internals::EdsDirectoryItemRef) -> Self {
        Self { handle }
    }

    pub fn as_raw(&self) -> crate::internals::EdsDirectoryItemRef {
        self.handle
    }

    pub fn get_info(&self) -> EdsResult<DirectoryItemInfo> {
        unsafe {
            let mut info: EdsDirectoryItemInfo = std::mem::zeroed();
            let err = EdsGetDirectoryItemInfo(self.handle, &mut info);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(info)
        }
    }

    pub fn get_attribute(&self) -> EdsResult<FileAttributes> {
        unsafe {
            let mut attribute: FileAttributes = std::mem::zeroed();
            let err = EdsGetAttribute(self.handle, &mut attribute);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(attribute)
        }
    }

    pub fn set_attribute(&self, attribute: FileAttributes) -> EdsResult<()> {
        unsafe {
            let err = EdsSetAttribute(self.handle, attribute);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn set_meta_image(&self, meta_type: u32, meta_data: &[u8]) -> EdsResult<()> {
        unsafe {
            let err = EdsSetMetaImage(
                self.handle,
                meta_type,
                meta_data.len() as u32,
                meta_data.as_ptr() as *const EdsVoid,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn delete(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsDeleteDirectoryItem(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    /// Downloads the file to the specified stream.
    ///
    /// After downloading, this automatically calls `download_complete()`.
    pub fn download(&self, stream: &Stream) -> EdsResult<()> {
        let info = self.get_info()?;
        let size = info.size;

        unsafe {
            let err = EdsDownload(self.handle, size, stream.as_raw());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }

        self.download_complete()?;
        Ok(())
    }

    /// Downloads the file to a path on disk.
    ///
    /// # Example
    /// ```no_run
    /// item.download_to_file("./photos/image.jpg")?;
    /// ```
    pub fn download_to_file<P: AsRef<Path>>(&self, path: P) -> EdsResult<()> {
        let stream = Stream::create_file(
            path,
            FileCreateDisposition::CreateAlways,
            StreamAccess::Write,
        )?;
        self.download(&stream)
    }

    /// Downloads the file to memory and returns the bytes.
    pub fn download_to_memory(&self) -> EdsResult<Vec<u8>> {
        let info = self.get_info()?;
        let stream = Stream::create_memory(info.size)?;

        unsafe {
            let err = EdsDownload(self.handle, info.size, stream.as_raw());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }

        self.download_complete()?;
        stream.read_all()
    }

    pub fn download_cancel(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsDownloadCancel(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    pub fn download_complete(&self) -> EdsResult<()> {
        unsafe {
            let err = EdsDownloadComplete(self.handle);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }

    /// Downloads the thumbnail to a stream.
    pub fn download_thumbnail(&self, stream: &Stream) -> EdsResult<()> {
        unsafe {
            let err = EdsDownloadThumbnail(self.handle, stream.as_raw());
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(())
    }
}
