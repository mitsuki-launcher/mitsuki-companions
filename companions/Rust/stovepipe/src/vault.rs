use std::env;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::{ptr, slice};

use anyhow::{Context, Result};
use rand_core::{OsRng, RngCore};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

pub struct Vault(PathBuf);

impl Vault {
    pub fn open() -> Result<Self> {
        let data = env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
        let folder = PathBuf::from(data).join("stovepipe");
        fs::create_dir_all(&folder)?;
        Ok(Self(folder))
    }

    pub fn device(&self) -> Result<String> {
        if let Some(id) = self.read("device")? {
            return Ok(String::from_utf8(id)?);
        }
        let mut bytes = [0; 20];
        OsRng.fill_bytes(&mut bytes);
        let id = hex::encode(bytes);
        fs::write(self.0.join("device"), &id)?;
        Ok(id)
    }

    pub fn session(&self) -> Result<Option<String>> {
        let Some(sealed) = self.read("session")? else {
            return Ok(None);
        };
        Ok(Some(String::from_utf8(unprotect(&sealed)?)?))
    }

    pub fn save_session(&self, refresh_token: &str) -> Result<()> {
        fs::write(self.0.join("session"), protect(refresh_token.as_bytes())?)?;
        Ok(())
    }

    pub fn forget(&self) -> Result<bool> {
        match fs::remove_file(self.0.join("session")) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    fn read(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.0.join(name)) {
            Ok(content) => Ok(Some(content)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
}

fn protect(plain: &[u8]) -> io::Result<Vec<u8>> {
    convert(plain, |input, output| unsafe {
        CryptProtectData(
            input,
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            output,
        )
    })
}

fn unprotect(sealed: &[u8]) -> io::Result<Vec<u8>> {
    convert(sealed, |input, output| unsafe {
        CryptUnprotectData(
            input,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            output,
        )
    })
}

fn convert(
    data: &[u8],
    call: impl FnOnce(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> i32,
) -> io::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    if call(&input, &mut output) == 0 {
        return Err(io::Error::last_os_error());
    }
    let result = unsafe { slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe { LocalFree(output.pbData.cast()) };
    Ok(result)
}
