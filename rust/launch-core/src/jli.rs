/*
 * Copyright (c) 2013, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.  Oracle designates this
 * particular file as subject to the "Classpath" exception as provided
 * by Oracle in the LICENSE file that accompanied this code.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */
use libc::{c_char, c_int, c_uchar, c_void};
use std::{ffi::CStr, fmt, mem, ptr};

type JliLaunch = unsafe extern "C" fn(
    c_int,
    *mut *mut c_char,
    c_int,
    *const *const c_char,
    c_int,
    *const *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    c_uchar,
    c_uchar,
    c_uchar,
    c_int,
) -> c_int;

#[derive(Debug)]
pub enum LaunchError {
    InvalidArguments,
    MissingLibrary,
    MissingEntry,
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArguments => "invalid JVM argument vector",
            Self::MissingLibrary => "the packaged libjli.so could not be loaded",
            Self::MissingEntry => "libjli.so has no JLI_Launch symbol",
        })
    }
}

struct Library(*mut c_void);
impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: this object owns one successful dlopen reference.
        unsafe { libc::dlclose(self.0) };
    }
}

/// Enter OpenJDK's JLI, preserving the original library lifetime and argument ABI.
///
/// # Safety
/// The library must provide OpenJDK's JLI_Launch ABI. The caller must ensure the
/// process permits launching an embedded JVM here (including its signal state).
pub unsafe fn launch_java(
    library: &CStr,
    mut args: Vec<Vec<u8>>,
    prepare: impl FnOnce(),
) -> Result<c_int, LaunchError> {
    let count = c_int::try_from(args.len()).map_err(|_| LaunchError::InvalidArguments)?;
    if count == 0
        || args[0].len() <= 1
        || args
            .iter()
            .any(|arg| CStr::from_bytes_with_nul(arg).is_err())
    {
        return Err(LaunchError::InvalidArguments);
    }
    let mut argv: Vec<*mut c_char> = args.iter_mut().map(|arg| arg.as_mut_ptr().cast()).collect();
    argv.push(ptr::null_mut());

    // SAFETY: callers require OpenJDK's libjli, and the filename is terminated.
    let handle = unsafe { libc::dlopen(library.as_ptr(), libc::RTLD_LAZY | libc::RTLD_GLOBAL) };
    if handle.is_null() {
        return Err(LaunchError::MissingLibrary);
    }
    let handle = Library(handle);
    // SAFETY: successful dlopen guarantees a valid handle. Check lookup before casting.
    let symbol = unsafe { libc::dlsym(handle.0, c"JLI_Launch".as_ptr()) };
    if symbol.is_null() {
        return Err(LaunchError::MissingEntry);
    }
    // Preserve the Android-side signal setup and OpenJDK's JLI call ABI.
    prepare();
    // SAFETY: caller selected a library with the OpenJDK ABI. argv and every
    // argument remain allocated and writable until JLI returns.
    let entry: JliLaunch = unsafe { mem::transmute(symbol) };
    let result = unsafe {
        entry(
            count,
            argv.as_mut_ptr(),
            0,
            ptr::null(),
            0,
            ptr::null(),
            c"1.8.0-internal".as_ptr(),
            c"1.8".as_ptr(),
            argv[0],
            argv[0],
            0,
            1,
            0,
            0,
        )
    };
    // As in the original bridge, keep libjli loaded for the remaining process lifetime.
    mem::forget(handle);
    Ok(result)
}
