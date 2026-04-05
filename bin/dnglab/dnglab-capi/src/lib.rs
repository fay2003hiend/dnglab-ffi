use rawler::analyze::{analyze_file_structure, analyze_metadata};
use rawler::raw_image_count_file;
use std::ffi::{CStr, CString};
use std::io::Error;
use std::os::raw::c_char;
use std::path::PathBuf;
use std::ptr;

unsafe fn pathbuf_from_c_char(ptr: *const c_char) -> Result<PathBuf, Error> {
    if ptr.is_null() {
        return Err(Error::other("NULL path provided"));
    }
    let c_str = unsafe { CStr::from_ptr(ptr) };
    let str_slice = c_str.to_str().map_err(|e| Error::other(format!("Utf8Error: {}", e)))?;
    Ok(PathBuf::from(str_slice))
}

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_analyze_metadata(path: *const c_char) -> *mut c_char {
    let impl_func = || -> Result<CString, Error> {
        let path_buf = unsafe { pathbuf_from_c_char(path) }?;
        let metadata = analyze_metadata(path_buf).map_err(|e| Error::other(format!("RawlerError: {}", e)))?;
        let json = serde_json::to_string_pretty(&metadata)?;
        CString::new(json).map_err(|e| Error::other(format!("NulError: {}", e)))
    };

    match impl_func() {
        Ok(json) => json.into_raw(),
        Err(e) => {
            eprintln!("dnglab_analyze_metadata failed: {}", e);
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_analyze_file_structure(path: *const c_char) -> *mut c_char {
    let impl_func = || -> Result<CString, Error> {
        let path_buf = unsafe { pathbuf_from_c_char(path) }?;
        let metadata = analyze_file_structure(path_buf).map_err(|e| Error::other(format!("RawlerError: {}", e)))?;
        let json = serde_json::to_string_pretty(&metadata)?;
        CString::new(json).map_err(|e| Error::other(format!("NulError: {}", e)))
    };

    match impl_func() {
        Ok(json) => json.into_raw(),
        Err(e) => {
            eprintln!("dnglab_analyze_metadata failed: {}", e);
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_raw_image_count_file(path: *const c_char) -> usize {
    let impl_func = || -> Result<usize, Error> {
        let path_buf = unsafe { pathbuf_from_c_char(path) }?;
        raw_image_count_file(path_buf).map_err(|e| Error::other(format!("RawlerError: {}", e)))
    };

    impl_func().unwrap_or_else(|e| {
        eprintln!("raw_image_count_file failed: {}", e);
        0
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { CString::from_raw(s) };
    }
}
