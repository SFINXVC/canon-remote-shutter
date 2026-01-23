use num_enum::{IntoPrimitive, TryFromPrimitive};

use crate::internals::{EdsDataType, EdsGetPropertyData, EdsGetPropertySize, EdsVoid};

pub type EdsResult<T> = Result<T, EdsError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdsError {
    Known(EdsErrorType),
    Unknown(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum EdsErrorType {
    /* ED-SDK Error Code Masks */
    IsSpecificMask = 0x80000000,
    ComponentIDMask = 0x7F000000,
    ReservedMask = 0x00FF0000,
    ErrorIDMask = 0x0000FFFF,

    /* ED-SDK Base Component IDs */
    CmpIdClientComponentID = 0x01000000,
    CmpIdLLSDKComponentID = 0x02000000,
    CmpIdHLSDKComponentID = 0x03000000,

    /* ED-SDK Functin Success Code */
    ErrOk = 0x00000000,

    /* Miscellaneous errors */
    Unimplemented = 0x00000001,
    InternalError = 0x00000002,
    MemAllocFailed = 0x00000003,
    MemFreeFailed = 0x00000004,
    OperationCancelled = 0x00000005,
    IncompatibleVersion = 0x00000006,
    NotSupported = 0x00000007,
    UnexpectedException = 0x00000008,
    ProtectionViolation = 0x00000009,
    MissingSubComponent = 0x0000000A,
    SelectionUnavailable = 0x0000000B,

    /* File errors */
    FileIOError = 0x00000020,
    FileTooManyOpen = 0x00000021,
    FileNotFound = 0x00000022,
    FileOpenError = 0x00000023,
    FileCloseError = 0x00000024,
    FileSeekError = 0x00000025,
    FileTellError = 0x00000026,
    FileReadError = 0x00000027,
    FileWriteError = 0x00000028,
    FilePermissionError = 0x00000029,
    FileDiskFullError = 0x0000002A,
    FileAlreadyExists = 0x0000002B,
    FileFormatUnrecognised = 0x0000002C,
    FileDataCorrupt = 0x0000002D,
    FileNamingNA = 0x0000002E,

    /* Directory errors */
    DirNotFoundError = 0x00000040,
    DirIOError = 0x00000041,
    DirEntryNotFoundError = 0x00000042,
    DirEntryExists = 0x00000043,
    DirNotEmpty = 0x00000044,

    /* Property errors */
    PropertiesUnavailable = 0x00000050,
    PropertiesMismatch = 0x00000051,
    PropertiesNotLoaded = 0x00000053,

    /* Function Parameter errors */
    InvalidParameter = 0x00000060,
    InvalidHandle = 0x00000061,
    InvalidPointer = 0x00000062,
    InvalidIndex = 0x00000063,
    InvalidLength = 0x00000064,
    InvalidFnPointer = 0x00000065,
    InvalidSortFn = 0x00000066,

    /* Device errors */
    DeviceNotFound = 0x00000080,
    DeviceBusy = 0x00000081,
    DeviceInvalid = 0x00000082,
    DeviceEmergency = 0x00000083,
    DeviceMemoryFull = 0x00000084,
    DeviceInternalError = 0x00000085,
    DeviceInvalidParameter = 0x00000086,
    DeviceNoDisk = 0x00000087,
    DeviceDiskError = 0x00000088,
    DeviceCfGateChanged = 0x00000089,
    DeviceDialChanged = 0x0000008A,
    DeviceNotInstalled = 0x0000008B,
    DeviceStayAwake = 0x0000008C,
    DeviceNotReleased = 0x0000008D,

    /* Stream errors */
    StreamIOError = 0x000000A0,
    StreamNotOpen = 0x000000A1,
    StreamAlreadyOpen = 0x000000A2,
    StreamOpenError = 0x000000A3,
    StreamCloseError = 0x000000A4,
    StreamSeekError = 0x000000A5,
    StreamTellError = 0x000000A6,
    StreamReadError = 0x000000A7,
    StreamWriteError = 0x000000A8,
    StreamPermissionError = 0x000000A9,
    StreamCouldntBeginThread = 0x000000AA,
    StreamBadOptions = 0x000000AB,
    StreamEndOfStream = 0x000000AC,

    /* Communications errors */
    CommPortIsInUse = 0x000000C0,
    CommDisconnected = 0x000000C1,
    CommDeviceIncompatible = 0x000000C2,
    CommBufferFull = 0x000000C3,
    CommUsbBusErr = 0x000000C4,

    /* Lock/Unlock */
    UsbDeviceLockError = 0x000000D0,
    UsbDeviceUnlockError = 0x000000D1,

    /* STI/WIA */
    StiUnknownError = 0x000000E0,
    StiInternalError = 0x000000E1,
    StiDeviceCreateError = 0x000000E2,
    StiDeviceReleaseError = 0x000000E3,
    DeviceNotLaunched = 0x000000E4,

    EnumNA = 0x000000F0,
    InvalidFnCall = 0x000000F1,
    HandleNotFound = 0x000000F2,
    InvalidId = 0x000000F3,
    WaitTimeoutError = 0x000000F4,

    /* PTP */
    SessionNotOpen = 0x00002003,
    InvalidTransactionId = 0x00002004,
    IncompleteTransfer = 0x00002007,
    InvalidStrageId = 0x00002008,
    DevicePropNotSupported = 0x0000200A,
    InvalidObjectFormatCode = 0x0000200B,
    SelfTestFailed = 0x00002011,
    PartialDeletion = 0x00002012,
    SpecificationByFormatUnsupported = 0x00002014,
    NoValidObjectInfo = 0x00002015,
    InvalidCodeFormat = 0x00002016,
    UnknownVendorCode = 0x00002017,
    CaptureAlreadyTerminated = 0x00002018,
    PtpDeviceBusy = 0x00002019,
    InvalidParentObject = 0x0000201A,
    InvalidDevicePropFormat = 0x0000201B,
    InvalidDevicePropValue = 0x0000201C,
    SessionAlreadyOpen = 0x0000201E,
    TransactionCancelled = 0x0000201F,
    SpecificationOfDestinationUnsupported = 0x00002020,
    NotCameraSupportSDKVersion = 0x00002021,

    /* PTP Vendor */
    UnknownCommand = 0x0000A001,
    OperationRefused = 0x0000A005,
    LensCoverClose = 0x0000A006,
    LowBattery = 0x0000A101,
    ObjectNotReady = 0x0000A102,
    CannotMakeObject = 0x0000A104,
    MemoryStatusNotReady = 0x0000A106,

    /* Take Picture errors */
    TakePictureAfNg = 0x00008D01,
    TakePictureReserved = 0x00008D02,
    TakePictureMirrorUpNg = 0x00008D03,
    TakePictureSensorCleaningNg = 0x00008D04,
    TakePictureSilenceNg = 0x00008D05,
    TakePictureNoCardNg = 0x00008D06,
    TakePictureCardNg = 0x00008D07,
    TakePictureCardProtectNg = 0x00008D08,
    TakePictureMovieCropNg = 0x00008D09,
    TakePictureStroboChargeNg = 0x00008D0A,
    TakePictureNoLensNg = 0x00008D0B,
    TakePictureSpecialMovieModeNg = 0x00008D0C,
    TakePictureLvRelProhibitModeNg = 0x00008D0D,
    TakePictureMovieModeNg = 0x00008D0E,
    TakePictureRetructedLensNg = 0x00008D0F,

    LastGenericErrorPlusOne = 0x000000F5,
}

impl From<u32> for EdsError {
    fn from(code: u32) -> Self {
        match EdsErrorType::try_from(code) {
            Ok(known) => EdsError::Known(known),
            Err(_) => EdsError::Unknown(code),
        }
    }
}

impl From<EdsErrorType> for EdsError {
    fn from(err: EdsErrorType) -> Self {
        EdsError::Known(err)
    }
}

impl std::fmt::Display for EdsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EdsError::Known(err) => write!(f, "EDSDK error: {:?} (0x{:08X})", err, u32::from(*err)),
            EdsError::Unknown(code) => write!(f, "EDSDK unknown error: 0x{:08X}", code),
        }
    }
}

impl std::error::Error for EdsError {}

impl std::fmt::Display for EdsErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<EdsError> for u32 {
    fn from(val: EdsError) -> Self {
        match val {
            EdsError::Known(err) => (err).into(),
            EdsError::Unknown(code) => code,
        }
    }
}

pub trait CameraProperty {
    fn to_u32(&self) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(i32)]
pub enum StreamAccess {
    Read = crate::internals::EdsAccess::kEdsAccess_Read as i32,
    Write = crate::internals::EdsAccess::kEdsAccess_Write as i32,
    ReadWrite = crate::internals::EdsAccess::kEdsAccess_ReadWrite as i32,
    Error = crate::internals::EdsAccess::kEdsAccess_Error as i32,
}

impl From<StreamAccess> for crate::internals::EdsAccess {
    fn from(val: StreamAccess) -> Self {
        match val {
            StreamAccess::Read => crate::internals::EdsAccess::kEdsAccess_Read,
            StreamAccess::Write => crate::internals::EdsAccess::kEdsAccess_Write,
            StreamAccess::ReadWrite => crate::internals::EdsAccess::kEdsAccess_ReadWrite,
            StreamAccess::Error => crate::internals::EdsAccess::kEdsAccess_Error,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(i32)]
pub enum SeekOrigin {
    Cur = crate::internals::EdsSeekOrigin::kEdsSeek_Cur as i32,
    Begin = crate::internals::EdsSeekOrigin::kEdsSeek_Begin as i32,
    End = crate::internals::EdsSeekOrigin::kEdsSeek_End as i32,
}

impl From<SeekOrigin> for crate::internals::EdsSeekOrigin {
    fn from(val: SeekOrigin) -> Self {
        match val {
            SeekOrigin::Cur => crate::internals::EdsSeekOrigin::kEdsSeek_Cur,
            SeekOrigin::Begin => crate::internals::EdsSeekOrigin::kEdsSeek_Begin,
            SeekOrigin::End => crate::internals::EdsSeekOrigin::kEdsSeek_End,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(i32)]
pub enum FileCreateDisposition {
    CreateNew =
        crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_CreateNew as i32,
    CreateAlways =
        crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_CreateAlways as i32,
    OpenExisting =
        crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_OpenExisting as i32,
    OpenAlways =
        crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_OpenAlways as i32,
    TruncateExsisting =
        crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_TruncateExsisting
            as i32,
}

impl From<FileCreateDisposition> for crate::internals::EdsFileCreateDisposition {
    fn from(val: FileCreateDisposition) -> Self {
        match val {
            FileCreateDisposition::CreateNew => crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_CreateNew,
            FileCreateDisposition::CreateAlways => crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_CreateAlways,
            FileCreateDisposition::OpenExisting => crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_OpenExisting,
            FileCreateDisposition::OpenAlways => crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_OpenAlways,
            FileCreateDisposition::TruncateExsisting => crate::internals::EdsFileCreateDisposition::kEdsFileCreateDisposition_TruncateExsisting,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum CameraCommand {
    TakePicture = crate::internals::kEdsCameraCommand_TakePicture,
    ExtendShutDownTimer = crate::internals::kEdsCameraCommand_ExtendShutDownTimer,
    BulbStart = crate::internals::kEdsCameraCommand_BulbStart,
    BulbEnd = crate::internals::kEdsCameraCommand_BulbEnd,
    DoEvfAf = crate::internals::kEdsCameraCommand_DoEvfAf,
    DriveLensEvf = crate::internals::kEdsCameraCommand_DriveLensEvf,
    DoClickWBEvf = crate::internals::kEdsCameraCommand_DoClickWBEvf,
    MovieSelectSwON = crate::internals::kEdsCameraCommand_MovieSelectSwON,
    MovieSelectSwOFF = crate::internals::kEdsCameraCommand_MovieSelectSwOFF,
    PressShutterButton = crate::internals::kEdsCameraCommand_PressShutterButton,
    RequestRollPitchLevel = crate::internals::kEdsCameraCommand_RequestRollPitchLevel,
    DrivePowerZoom = crate::internals::kEdsCameraCommand_DrivePowerZoom,
    SetRemoteShootingMode = crate::internals::kEdsCameraCommand_SetRemoteShootingMode,
    RequestSensorCleaning = crate::internals::kEdsCameraCommand_RequestSensorCleaning,
    SetModeDialDisable = crate::internals::kEdsCameraCommand_SetModeDialDisable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum CameraSettingProperty {
    Unknown = crate::internals::kEdsPropID_Unknown,
    ProductName = crate::internals::kEdsPropID_ProductName,
    MakerName = crate::internals::kEdsPropID_MakerName,
    DateTime = crate::internals::kEdsPropID_DateTime,
    FirmwareVersion = crate::internals::kEdsPropID_FirmwareVersion,
    BatteryLevel = crate::internals::kEdsPropID_BatteryLevel,
    SaveTo = crate::internals::kEdsPropID_SaveTo,
    CurrentStorage = crate::internals::kEdsPropID_CurrentStorage,
    CurrentFolder = crate::internals::kEdsPropID_CurrentFolder,
    BatteryQuality = crate::internals::kEdsPropID_BatteryQuality,
    BodyIDEx = crate::internals::kEdsPropID_BodyIDEx,
    HDDirectoryStructure = crate::internals::kEdsPropID_HDDirectoryStructure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum CaptureProperty {
    AEMode = crate::internals::kEdsPropID_AEMode,
    ISOSpeed = crate::internals::kEdsPropID_ISOSpeed,
    MeteringMode = crate::internals::kEdsPropID_MeteringMode,
    AFMode = crate::internals::kEdsPropID_AFMode,
    Av = crate::internals::kEdsPropID_Av,
    Tv = crate::internals::kEdsPropID_Tv,
    ExposureCompensation = crate::internals::kEdsPropID_ExposureCompensation,
    FocalLength = crate::internals::kEdsPropID_FocalLength,
    AvailableShots = crate::internals::kEdsPropID_AvailableShots,
    Bracket = crate::internals::kEdsPropID_Bracket,
    WhiteBalanceBracket = crate::internals::kEdsPropID_WhiteBalanceBracket,
    LensName = crate::internals::kEdsPropID_LensName,
    AEBracket = crate::internals::kEdsPropID_AEBracket,
    FEBracket = crate::internals::kEdsPropID_FEBracket,
    ISOBracket = crate::internals::kEdsPropID_ISOBracket,
    NoiseReduction = crate::internals::kEdsPropID_NoiseReduction,
    FlashOn = crate::internals::kEdsPropID_FlashOn,
    RedEye = crate::internals::kEdsPropID_RedEye,
    FlashMode = crate::internals::kEdsPropID_FlashMode,
    LensStatus = crate::internals::kEdsPropID_LensStatus,
    Artist = crate::internals::kEdsPropID_Artist,
    Copyright = crate::internals::kEdsPropID_Copyright,
    AEModeSelect = crate::internals::kEdsPropID_AEModeSelect,
    PowerZoomSpeed = crate::internals::kEdsPropID_PowerZoom_Speed,
    ColorFilter = crate::internals::kEdsPropID_ColorFilter,
    DigitalZoomSetting = crate::internals::kEdsPropID_DigitalZoomSetting,
    AfLockState = crate::internals::kEdsPropID_AfLockState,
    BrightnessSetting = crate::internals::kEdsPropID_BrightnessSetting,
    IBISHighResoShot = crate::internals::kEdsPropID_IBIS_HighResoShot,
    StillFileNameSetting = crate::internals::kEdsPropID_StillFileNameSetting,
    StillFileNameUserSet1 = crate::internals::kEdsPropID_StillFileNameUserSet1,
    StillFileNameUserSet2 = crate::internals::kEdsPropID_StillFileNameUserSet2,
    StillFolderName = crate::internals::kEdsPropID_StillFolderName,
    MovieFileNameIndex = crate::internals::kEdsPropID_MovieFileNameIndex,
    MovieFileNameReelNo = crate::internals::kEdsPropID_MovieFileNameReelNo,
    MovieFileNameClipNo = crate::internals::kEdsPropID_MovieFileNameClipNo,
    MovieFileNameUserDef = crate::internals::kEdsPropID_MovieFileNameUserDef,
}

impl CameraProperty for CameraSettingProperty {
    fn to_u32(&self) -> u32 {
        (*self).into()
    }
}

impl CameraProperty for CaptureProperty {
    fn to_u32(&self) -> u32 {
        (*self).into()
    }
}

pub trait EdsTypedProperty: Sized {
    /// Gets a property value from the camera or image object.
    ///
    /// # Safety
    ///
    /// The `handle` must be a valid EDSDK object reference.
    unsafe fn from_property(
        handle: crate::internals::EdsBaseRef,
        prop_id: u32,
        param: i32,
    ) -> EdsResult<Self>;
}

impl EdsTypedProperty for u32 {
    unsafe fn from_property(
        handle: crate::internals::EdsBaseRef,
        prop_id: u32,
        param: i32,
    ) -> EdsResult<Self> {
        let mut value: u32 = 0;
        unsafe {
            let err = EdsGetPropertyData(
                handle,
                prop_id,
                param,
                std::mem::size_of::<u32>() as u32,
                &mut value as *mut _ as *mut EdsVoid,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
        }
        Ok(value)
    }
}

impl EdsTypedProperty for String {
    unsafe fn from_property(
        handle: crate::internals::EdsBaseRef,
        prop_id: u32,
        param: i32,
    ) -> EdsResult<Self> {
        unsafe {
            let mut data_type = EdsDataType::kEdsDataType_Unknown;
            let mut size: u32 = 0;

            let err = EdsGetPropertySize(handle, prop_id, param, &mut data_type, &mut size);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }

            let mut buffer = vec![0u8; size as usize];
            let err = EdsGetPropertyData(
                handle,
                prop_id,
                param,
                size,
                buffer.as_mut_ptr() as *mut _ as *mut EdsVoid,
            );
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }

            if let Some(&0) = buffer.last() {
                buffer.pop();
            }

            Ok(String::from_utf8_lossy(&buffer).into_owned())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum CameraStatusCommand {
    UILock = crate::internals::kEdsCameraStatusCommand_UILock,
    UIUnLock = crate::internals::kEdsCameraStatusCommand_UIUnLock,
    EnterDirectTransfer = crate::internals::kEdsCameraStatusCommand_EnterDirectTransfer,
    ExitDirectTransfer = crate::internals::kEdsCameraStatusCommand_ExitDirectTransfer,
}

/// Controls where captured images are saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum SaveTo {
    /// Save to camera's memory card only.
    Camera = 1,
    /// Save to host computer only.
    Host = 2,
    /// Save to both camera and host.
    Both = 3,
}

impl CameraProperty for SaveTo {
    fn to_u32(&self) -> u32 {
        (*self).into()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Capacity {
    pub number_of_free_clusters: i32,
    pub bytes_per_sector: i32,
    pub reset: bool,
}

impl From<Capacity> for crate::internals::EdsCapacity {
    fn from(val: Capacity) -> Self {
        crate::internals::EdsCapacity {
            numberOfFreeClusters: val.number_of_free_clusters,
            bytesPerSector: val.bytes_per_sector,
            reset: if val.reset { 1 } else { 0 },
        }
    }
}

#[derive(Debug)]
pub struct EvfImage {
    pub(crate) handle: crate::internals::EdsEvfImageRef,
}

impl Drop for EvfImage {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl EvfImage {
    pub fn new(handle: crate::internals::EdsEvfImageRef) -> Self {
        Self { handle }
    }

    pub fn as_raw(&self) -> crate::internals::EdsEvfImageRef {
        self.handle
    }

    pub fn create(stream: &crate::Stream) -> EdsResult<Self> {
        use crate::internals::EdsCreateEvfImageRef;
        unsafe {
            let mut evf_image_ref = std::ptr::null_mut();
            let err = EdsCreateEvfImageRef(stream.as_raw(), &mut evf_image_ref);
            if err != EdsErrorType::ErrOk.into() {
                return Err(EdsError::from(err));
            }
            Ok(Self::new(evf_image_ref))
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FramePoint {
    pub x: i32,
    pub y: i32,
}

impl FramePoint {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Wrapper for EDSDK flash setting reference.
#[derive(Debug)]
pub struct FlashRef {
    pub(crate) handle: crate::internals::EdsFlashRef,
}

impl Drop for FlashRef {
    fn drop(&mut self) {
        unsafe {
            crate::internals::EdsRelease(self.handle);
        }
    }
}

impl FlashRef {
    pub fn new(handle: crate::internals::EdsFlashRef) -> Self {
        Self { handle }
    }

    pub fn as_raw(&self) -> crate::internals::EdsFlashRef {
        self.handle
    }
}
