use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use anyhow::{Context, Result, ensure};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READWRITE,
    UnmapViewOfFile,
};

use crate::wide;

pub struct Mapping {
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    _handle: OwnedHandle,
}

impl Mapping {
    pub fn create(name: &str, size: usize, data: &[u8]) -> Result<Self> {
        ensure!(
            data.len() < size,
            "{} bytes do not fit in {size}",
            data.len()
        );
        let handle = unsafe {
            CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                ptr::null(),
                PAGE_READWRITE,
                0,
                size.try_into()?,
                wide(name).as_ptr(),
            )
        };
        if handle.is_null() {
            return Err(io::Error::last_os_error()).context("could not create the shared memory");
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        let view = unsafe { MapViewOfFile(handle.as_raw_handle(), FILE_MAP_WRITE, 0, 0, size) };
        if view.Value.is_null() {
            return Err(io::Error::last_os_error()).context("could not open the shared memory");
        }
        unsafe { ptr::copy_nonoverlapping(data.as_ptr(), view.Value.cast(), data.len()) };
        Ok(Self {
            view,
            _handle: handle,
        })
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        unsafe { UnmapViewOfFile(self.view) };
    }
}
