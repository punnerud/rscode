//! The C library the browser target lacks, for the C code linked into the page (Oniguruma): the allocator over
//! Rust's, each block behind a header that holds its size.
#![allow(unsafe_code, clippy::missing_safety_doc)]

use std::alloc::{Layout, alloc, dealloc, realloc as rust_realloc};

const HEADER: usize = 16;

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size + HEADER, HEADER).expect("a block's layout")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: usize) -> *mut u8 {
    // SAFETY: the layout is never zero sized; the header fits before the block handed out.
    unsafe {
        let block = alloc(layout(size));
        if block.is_null() {
            return block;
        }
        block.cast::<usize>().write(size);
        block.add(HEADER)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else { return std::ptr::null_mut() };
    // SAFETY: `malloc` returns `total` writable bytes or null.
    unsafe {
        let block = malloc(total);
        if !block.is_null() {
            block.write_bytes(0, total);
        }
        block
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(block: *mut u8) {
    if block.is_null() {
        return;
    }
    // SAFETY: `block` came from `malloc`, so its size is in the header before it.
    unsafe {
        let start = block.sub(HEADER);
        dealloc(start, layout(start.cast::<usize>().read()));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn realloc(block: *mut u8, size: usize) -> *mut u8 {
    if block.is_null() {
        // SAFETY: as `malloc`.
        return unsafe { malloc(size) };
    }
    // SAFETY: `block` came from `malloc`, so its size is in the header before it.
    unsafe {
        let start = block.sub(HEADER);
        let moved = rust_realloc(start, layout(start.cast::<usize>().read()), size + HEADER);
        if moved.is_null() {
            return moved;
        }
        moved.cast::<usize>().write(size);
        moved.add(HEADER)
    }
}
