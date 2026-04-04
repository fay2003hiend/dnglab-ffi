use std::ffi::{CString};
use std::os::raw::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_version() -> *mut c_char {
    let greeting = "Hello, world!".to_string();
    CString::new(greeting).unwrap().into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn dnglab_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { CString::from_raw(s) };
    }
}