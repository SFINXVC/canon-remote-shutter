//! Camera event types for EDSDK event handling.
//!
//! This module provides Rust enums for all EDSDK event types, allowing type-safe
//! event handling instead of raw u32 values.

use num_enum::{IntoPrimitive, TryFromPrimitive};

use crate::DirectoryItem;

/// Property events indicate changes to camera properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum PropertyEvent {
    /// Notifies all property events.
    All = crate::internals::kEdsPropertyEvent_All,
    /// Notifies that a camera property value has been changed.
    PropertyChanged = crate::internals::kEdsPropertyEvent_PropertyChanged,
    /// Notifies that the property description has changed.
    PropertyDescChanged = crate::internals::kEdsPropertyEvent_PropertyDescChanged,
    /// Notifies that the property description (extended) has changed.
    PropertyDescExChanged = crate::internals::kEdsPropertyEvent_PropertyDescExChanged,
}

/// Object events indicate changes to directory items, volumes, and folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum ObjectEvent {
    /// Notifies all object events.
    All = crate::internals::kEdsObjectEvent_All,
    /// Notifies that the volume info has changed.
    VolumeInfoChanged = crate::internals::kEdsObjectEvent_VolumeInfoChanged,
    /// Notifies that items in the volume have been updated.
    VolumeUpdateItems = crate::internals::kEdsObjectEvent_VolumeUpdateItems,
    /// Notifies that items in the folder have been updated.
    FolderUpdateItems = crate::internals::kEdsObjectEvent_FolderUpdateItems,
    /// Notifies that a directory item has been created.
    DirItemCreated = crate::internals::kEdsObjectEvent_DirItemCreated,
    /// Notifies that a directory item has been removed.
    DirItemRemoved = crate::internals::kEdsObjectEvent_DirItemRemoved,
    /// Notifies that information about a directory item has changed.
    DirItemInfoChanged = crate::internals::kEdsObjectEvent_DirItemInfoChanged,
    /// Notifies that the contents of a directory item have changed.
    DirItemContentChanged = crate::internals::kEdsObjectEvent_DirItemContentChanged,
    /// Notifies that a file transfer is requested.
    DirItemRequestTransfer = crate::internals::kEdsObjectEvent_DirItemRequestTransfer,
    /// Notifies that a direct transfer is requested.
    DirItemRequestTransferDT = crate::internals::kEdsObjectEvent_DirItemRequestTransferDT,
    /// Notifies that a direct transfer has been cancelled.
    DirItemCancelTransferDT = crate::internals::kEdsObjectEvent_DirItemCancelTransferDT,
    /// Notifies that a volume has been added.
    VolumeAdded = crate::internals::kEdsObjectEvent_VolumeAdded,
    /// Notifies that a volume has been removed.
    VolumeRemoved = crate::internals::kEdsObjectEvent_VolumeRemoved,
}

/// State events indicate changes to camera state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive, IntoPrimitive)]
#[repr(u32)]
pub enum StateEvent {
    /// Notifies all state events.
    All = crate::internals::kEdsStateEvent_All,
    /// Notifies that the camera is shutting down.
    Shutdown = crate::internals::kEdsStateEvent_Shutdown,
    /// Notifies that the job status has changed.
    JobStatusChanged = crate::internals::kEdsStateEvent_JobStatusChanged,
    /// Notifies that the camera will soon shut down.
    WillSoonShutDown = crate::internals::kEdsStateEvent_WillSoonShutDown,
    /// Notifies that the shutdown timer has been updated.
    ShutDownTimerUpdate = crate::internals::kEdsStateEvent_ShutDownTimerUpdate,
    /// Notifies that a capture error has occurred.
    CaptureError = crate::internals::kEdsStateEvent_CaptureError,
    /// Notifies that an internal error has occurred.
    InternalError = crate::internals::kEdsStateEvent_InternalError,
    /// Notifies the result of AF operation.
    AfResult = crate::internals::kEdsStateEvent_AfResult,
    /// Notifies bulb exposure time.
    BulbExposureTime = crate::internals::kEdsStateEvent_BulbExposureTime,
    /// Notifies that the power zoom info has changed.
    PowerZoomInfoChanged = crate::internals::kEdsStateEvent_PowerZoomInfoChanged,
}

/// A unified camera event that can represent any type of EDSDK event.
///
/// This enum provides a type-safe way to handle camera events with their
/// associated data, instead of dealing with raw pointers and u32 values.
#[derive(Debug)]
pub enum CameraEvent {
    /// A property event with the property ID and parameter.
    Property {
        /// The type of property event that occurred.
        event: PropertyEvent,
        /// The ID of the property that changed.
        property_id: u32,
        /// Additional parameter associated with the event.
        param: u32,
    },
    /// An object event with the associated directory item.
    Object {
        /// The type of object event that occurred.
        event: ObjectEvent,
        /// The directory item associated with the event.
        object: DirectoryItem,
    },
    /// A state event with additional event data.
    State {
        /// The type of state event that occurred.
        event: StateEvent,
        /// Additional data associated with the event.
        event_data: u32,
    },
}

impl CameraEvent {
    /// Creates a new property event.
    pub fn property(event: PropertyEvent, property_id: u32, param: u32) -> Self {
        Self::Property {
            event,
            property_id,
            param,
        }
    }

    /// Creates a new object event.
    pub fn object(event: ObjectEvent, object: DirectoryItem) -> Self {
        Self::Object { event, object }
    }

    /// Creates a new state event.
    pub fn state(event: StateEvent, event_data: u32) -> Self {
        Self::State { event, event_data }
    }
}
