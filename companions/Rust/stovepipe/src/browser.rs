use std::io;
use std::ptr;

use anyhow::{Result, ensure};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::wide::wide;

const SHELL_EXECUTE_ERRORS: isize = 32;

pub fn open(url: &str) -> Result<()> {
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            wide("open").as_ptr(),
            wide(url).as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    ensure!(
        result as isize > SHELL_EXECUTE_ERRORS,
        "could not open the browser: {}",
        io::Error::last_os_error()
    );
    Ok(())
}
