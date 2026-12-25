//! A text that JavaScript and WASM pass to each other is a `u64`, with the
//! address of its UTF-8 bytes in the upper 32 bits and their number in the
//! lower ones. JavaScript allocates a parameter, and the function frees it.
//! JavaScript frees a result.

use prelude::Postfix;

use crate::{CompiledFile, PluginFile, compile_file, compile_file_after_panic};

#[unsafe(no_mangle)]
pub extern "C" fn allocate(length: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; length].into_boxed_slice()).cast::<u8>()
}

/// # Safety
/// `text` has the address and the length of one `allocate`, or is one result.
/// It was not passed to a function before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(text: u64) {
    drop(unsafe { bytes(text) });
}

/// The result is the JSON text of a `CompiledFile`.
///
/// # Safety
/// Each parameter is as for `free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn compile(filename: u64, root: u64, config: u64, text: u64) -> u64 {
    let [filename, root, config, text] =
        [filename, root, config, text].map(|text| unsafe { string(text) });
    let file = PluginFile {
        filename: filename.as_str(),
        root: root.as_str(),
        config: config.as_str(),
    };
    give(compile_file(file.reference(), text.as_str()).reference())
}

/// The result is the JSON text of a `CompiledFile`.
///
/// # Safety
/// The parameter is as for `free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn compile_after_panic(text: u64) -> u64 {
    let text = unsafe { string(text) };
    give(compile_file_after_panic(text.as_str()).reference())
}

unsafe fn string(text: u64) -> String {
    String::from_utf8_lossy(unsafe { bytes(text) }.as_ref()).into_owned()
}

unsafe fn bytes(text: u64) -> Box<[u8]> {
    let start = (text >> 32) as usize as *mut u8;
    let length = (text & u64::from(u32::MAX)) as usize;
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(start, length)) }
}

fn give(result: &CompiledFile) -> u64 {
    let json = serde_json::to_vec(result)
        .expect("a CompiledFile has only string keys")
        .into_boxed_slice();
    let length = json.len() as u64;
    ((Box::into_raw(json).cast::<u8>() as u64) << 32) | length
}
