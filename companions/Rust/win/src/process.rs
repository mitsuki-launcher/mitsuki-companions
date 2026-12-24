use std::io;
use std::mem;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{INVALID_HANDLE_VALUE, WAIT_FAILED};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};

const POLL: Duration = Duration::from_millis(20);

pub struct Process {
    pub id: u32,
    handle: OwnedHandle,
}

impl Process {
    pub fn child_of(parent: u32, name: &str, timeout: Duration) -> io::Result<Option<Self>> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let child = snapshot()?.into_iter().find(|entry| {
                entry.th32ParentProcessID == parent && exe(entry).eq_ignore_ascii_case(name)
            });
            if let Some(child) = child {
                return Self::open(child.th32ProcessID).map(Some);
            }
            thread::sleep(POLL);
        }
        Ok(None)
    }

    pub fn wait(&self) -> io::Result<()> {
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), INFINITE) } {
            WAIT_FAILED => Err(io::Error::last_os_error()),
            _ => Ok(()),
        }
    }

    fn open(id: u32) -> io::Result<Self> {
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        Ok(Self { id, handle })
    }
}

fn snapshot() -> io::Result<Vec<PROCESSENTRY32W>> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..unsafe { mem::zeroed() }
    };
    let mut entries = Vec::new();
    let mut found = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
    while found != 0 {
        entries.push(entry);
        found = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    Ok(entries)
}

fn exe(entry: &PROCESSENTRY32W) -> String {
    let name = &entry.szExeFile;
    let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..end])
}
