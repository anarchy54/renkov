//! WebAssembly interface without glue code. See vscode/src/renkov.js for the caller.

use renkov_core::{format_range, Options};

/// Allocates `len` bytes for the caller to fill.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// Frees memory from `alloc` or `format`.
///
/// # Safety
/// `ptr` and `len` have to be those of one allocation that was not freed yet.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)));
}

/// Formats the text at `ptr`; `options` are lines of `name=value`.
///
/// The result consists of three little-endian u32 (its own size, the length of the
/// text and the length of the problems), followed by the text and the problems
/// (one line each: start and end in the formatted text, the message and the start in the
/// original text, separated by tabs).
/// `start..end` limits formatting to the statements in that range.
///
/// # Safety
/// Both pointers have to point to valid UTF-8 of the given length.
#[no_mangle]
pub unsafe extern "C" fn format(
    ptr: *const u8,
    len: usize,
    options: *const u8,
    options_len: usize,
    start: usize,
    end: usize,
) -> *mut u8 {
    let text = std::str::from_utf8_unchecked(std::slice::from_raw_parts(ptr, len));
    let settings = std::str::from_utf8_unchecked(std::slice::from_raw_parts(options, options_len));
    let mut opts = Options::default();
    for (name, value) in settings.lines().filter_map(|l| l.split_once('=')) {
        // Invalid settings keep their default.
        let _ = opts.set(name, value);
    }
    let range = (start > 0 || end < len).then_some(start..end);
    let result = format_range(text, range, &opts);
    let mut problems = String::new();
    for p in &result.problems {
        problems += &format!("{}\t{}\t{}\t{}\n", p.formatted_start, p.formatted_start + p.end - p.start, p.message.replace(['\n', '\t'], " "), p.start);
    }
    let size = 12 + result.text.len() + problems.len();
    let mut out = Vec::with_capacity(size);
    for n in [size, result.text.len(), problems.len()] {
        out.extend_from_slice(&(n as u32).to_le_bytes());
    }
    out.extend_from_slice(result.text.as_bytes());
    out.extend_from_slice(problems.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}
