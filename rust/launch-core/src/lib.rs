mod jli;

use jni::{
    JNIEnv,
    objects::{JObject, JObjectArray, JString},
    strings::JNIString,
    sys::{JNIEnv as RawEnv, jint, jobjectArray},
};
use std::{
    ffi::CStr,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

pub use jli::{LaunchError, launch_java};

const MANAGED_PREFIXES: &[&[u8]] = &[
    b"-Xms",
    b"-Xmx",
    b"-d32",
    b"-d64",
    b"-Xint",
    b"-XX:+UseTransparentHugePages",
    b"-XX:+UseLargePagesInMetaspace",
    b"-XX:+UseLargePages",
    b"-Dorg.lwjgl.opengl.libname",
    b"-Dorg.lwjgl.freetype.libname",
    b"-XX:ActiveProcessorCount",
];

/// Match the original launcher: keep user argument order and append managed options.
pub fn configure_jvm(
    mut args: Vec<JNIString>,
    initial_heap: i32,
    max_heap: i32,
    openal: &CStr,
    freetype: &CStr,
    processors: i32,
) -> Vec<JNIString> {
    args.retain(|arg| {
        !MANAGED_PREFIXES
            .iter()
            .any(|prefix| arg.to_bytes().starts_with(prefix))
    });
    args.push(format!("-Xms{initial_heap}M").into());
    args.push(format!("-Xmx{max_heap}M").into());
    args.push(native_option(b"-Dorg.lwjgl.openal.libname=", openal));
    args.push(native_option(b"-Dorg.lwjgl.freetype.libname=", freetype));
    args.push("-Dorg.lwjgl.spvc.libname=spirv-cross-c-shared".into());
    args.push("-Dorg.lwjgl.system.allocator=system".into());
    args.push(format!("-XX:ActiveProcessorCount={processors}").into());
    args
}

fn native_option(prefix: &[u8], path: &CStr) -> JNIString {
    let bytes = [prefix, path.to_bytes_with_nul()].concat();
    // Only callers providing Java strings reach this helper in the launcher.
    // Copy their modified UTF-8 bytes without re-encoding filenames.
    unsafe { jni::strings::JNIStr::from_ptr(bytes.as_ptr().cast()).to_owned() }
}

fn read_args(env: &mut JNIEnv, array: &JObjectArray) -> jni::errors::Result<Vec<JNIString>> {
    let count = env.get_array_length(array)?;
    let mut args = Vec::with_capacity(count as usize);
    for i in 0..count {
        let arg = env.get_object_array_element(array, i)?;
        let arg = env.auto_local(JString::from(arg));
        let text = env.get_string(&arg)?;
        args.push(text.to_owned());
    }
    Ok(args)
}

fn throw_if_clear(env: &mut JNIEnv, message: &str) {
    if matches!(env.exception_check(), Ok(false)) {
        let _ = env.throw_new("java/lang/IllegalStateException", message);
    }
}

/// The Android C bridge passes the current JNI environment and its original
/// signal setup callback. The JVM exit code propagates unchanged.
///
/// # Safety
/// Call on the owning JNI thread with live JNI references. The callback must
/// be callable once before the embedded JVM is entered.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bloco_launch_jvm(
    raw_env: *mut RawEnv,
    raw_args: jobjectArray,
    prepare: extern "C" fn(),
) -> jint {
    if raw_args.is_null() {
        return 0; // Preserve VMLauncher's existing null-array result.
    }
    // SAFETY: the Android bridge supplies the JNI environment and array from
    // the same call. These wrappers stay on the same thread.
    let Ok(mut env) = (unsafe { JNIEnv::from_raw(raw_env) }) else {
        return -1;
    };
    let array = unsafe { JObjectArray::from_raw(raw_args) };
    match catch_unwind(AssertUnwindSafe(|| {
        let args = read_args(&mut env, &array).ok()?;
        unsafe {
            launch_java(
                c"libjli.so",
                args.iter()
                    .map(|arg| arg.to_bytes_with_nul().to_vec())
                    .collect(),
                || prepare(),
            )
        }
        .inspect_err(|error| eprintln!("Bloco LaunchCore: {error}"))
        .ok()
    })) {
        Ok(Some(code)) => code,
        _ => -1,
    }
}

/// Supplies the final JVM options to the Java/Kotlin launcher.
///
/// # Safety
/// The pointers must be live JNI references from this native call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bloco_prepare_jvm_args(
    raw_env: *mut RawEnv,
    raw_args: jobjectArray,
    initial_heap: jint,
    max_heap: jint,
    raw_openal: jni::sys::jstring,
    raw_freetype: jni::sys::jstring,
    processors: jint,
) -> jobjectArray {
    // SAFETY: all JNI pointers come from VMLauncher.prepareJvmArgs.
    let Ok(mut env) = (unsafe { JNIEnv::from_raw(raw_env) }) else {
        return ptr::null_mut();
    };
    let array = unsafe { JObjectArray::from_raw(raw_args) };
    let openal = unsafe { JString::from_raw(raw_openal) };
    let freetype = unsafe { JString::from_raw(raw_freetype) };
    let result = catch_unwind(AssertUnwindSafe(|| -> jni::errors::Result<_> {
        let args = read_args(&mut env, &array)?;
        let openal = env.get_string(&openal)?.to_owned();
        let freetype = env.get_string(&freetype)?.to_owned();
        let args = configure_jvm(args, initial_heap, max_heap, &openal, &freetype, processors);
        let count = jint::try_from(args.len())
            .map_err(|_| jni::errors::Error::JniCall(jni::errors::JniError::InvalidArguments))?;
        let out = env.new_object_array(count, "java/lang/String", JObject::null())?;
        for (i, arg) in args.into_iter().enumerate() {
            let arg = env.auto_local(env.new_string(arg)?);
            env.set_object_array_element(&out, i as jint, &arg)?;
        }
        Ok(out.into_raw())
    }));
    match result {
        Ok(Ok(array)) => array,
        _ => {
            throw_if_clear(
                &mut env,
                "Rust could not prepare the Minecraft JVM arguments",
            );
            ptr::null_mut()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_original_order_and_replaces_the_options_managed_by_zalith() {
        let incoming = [
            "-Dexample=um mundo",
            "-Xms1024M",
            "-Xmx4096M",
            "-Dorg.lwjgl.opengl.libname=another.so",
            "-XX:+UseLargePagesInMetaspace",
            "-d64",
            "-Dexample=segunda opção",
            "-XX:ActiveProcessorCount=64",
        ];
        let args = configure_jvm(
            incoming.into_iter().map(JNIString::from).collect(),
            512,
            1200,
            &JNIString::from("/data/user/0/ação 🚀/libopenal.so"),
            c"/runtime/lwjgl/libfreetype.so",
            8,
        );
        let args: Vec<String> = args.into_iter().map(String::from).collect();
        assert_eq!(
            args,
            [
                "-Dexample=um mundo",
                "-Dexample=segunda opção",
                "-Xms512M",
                "-Xmx1200M",
                "-Dorg.lwjgl.openal.libname=/data/user/0/ação 🚀/libopenal.so",
                "-Dorg.lwjgl.freetype.libname=/runtime/lwjgl/libfreetype.so",
                "-Dorg.lwjgl.spvc.libname=spirv-cross-c-shared",
                "-Dorg.lwjgl.system.allocator=system",
                "-XX:ActiveProcessorCount=8",
            ],
        );
    }
}
