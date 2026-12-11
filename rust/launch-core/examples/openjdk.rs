// Exercises the actual OpenJDK launcher from a separate host process.
use std::{ffi::CString, os::unix::ffi::OsStrExt, process::ExitCode};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let libjli = CString::new(arguments.next().expect("libjli path").as_bytes()).unwrap();
    let arguments = arguments
        .map(|arg| CString::new(arg.as_bytes()).unwrap().into_bytes_with_nul())
        .collect();

    // SAFETY: this command is a standalone process; the test supplies OpenJDK's libjli.
    match unsafe { bloco_launch_core::launch_java(&libjli, arguments, || {}) } {
        Ok(code) => ExitCode::from(code as u8),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
