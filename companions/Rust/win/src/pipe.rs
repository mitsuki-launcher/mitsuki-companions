use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::ptr;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};

use crate::wide::wide;

const BUFFER: u32 = u16::MAX as u32;

pub struct Listener(File);

impl Listener {
    pub fn bind(name: &str) -> io::Result<Self> {
        let name = wide(name);
        let handle = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                BUFFER,
                BUFFER,
                0,
                ptr::null(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(unsafe { File::from_raw_handle(handle) }))
    }

    pub fn accept(self) -> io::Result<File> {
        if unsafe { ConnectNamedPipe(self.0.as_raw_handle(), ptr::null_mut()) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_PIPE_CONNECTED as i32) {
                return Err(error);
            }
        }
        Ok(self.0)
    }

    pub fn accept_within(self, timeout: Duration) -> io::Result<File> {
        let (accepted, on_accept) = mpsc::channel();
        thread::spawn(move || accepted.send(self.accept()));
        on_accept
            .recv_timeout(timeout)
            .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
    }
}
