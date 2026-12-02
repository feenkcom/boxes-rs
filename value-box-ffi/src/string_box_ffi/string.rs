use std::ops::Range;
use string_box::StringBox;
use value_box::{BorrowedPtr, OwnedPtr, ReturnBoxerResult};

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_create() -> OwnedPtr<StringBox> {
    OwnedPtr::new(StringBox::new())
}

/// I copy the data (must *not* contain zero-byte).
/// length must not include the zero-byte
///
/// # Safety
///
/// `data` must be valid for reads of `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boxer_string_from_byte_string(
    data: *const u8,
    length: usize,
) -> OwnedPtr<StringBox> {
    OwnedPtr::new(unsafe { StringBox::from_byte_string_data(data, length) })
}

/// I copy the data (must *not* contain zero-byte).
/// length must not include the zero-byte
///
/// # Safety
///
/// `data` must be valid for reads of `length` `u32` values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boxer_string_from_wide_string(
    data: *const u32,
    length: usize,
) -> OwnedPtr<StringBox> {
    OwnedPtr::new(unsafe { StringBox::from_wide_string_data(data, length) })
}

/// I copy the data (must contain zero-byte).
/// length must not include the zero-byte
///
/// # Safety
///
/// `data` must be valid for reads of `length + 1` bytes and must point to a
/// nul-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boxer_string_from_utf8_string(
    data: *const u8,
    length: usize,
) -> OwnedPtr<StringBox> {
    OwnedPtr::new(unsafe { StringBox::from_utf8_string_data(data, length) })
}

/// Copy exactly `length` UTF-8 bytes, preserving embedded NULs.
/// A zero length creates an empty string. Invalid UTF-8 or a null pointer with
/// a nonzero length returns a null handle.
///
/// # Safety
///
/// A non-null `data` must be readable for `length` bytes during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boxer_string_from_utf8_buffer(
    data: *const u8,
    length: usize,
) -> OwnedPtr<StringBox> {
    if length == 0 {
        return boxer_string_create();
    }
    if data.is_null() || length > isize::MAX as usize {
        return OwnedPtr::null();
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, length) };
    match std::str::from_utf8(bytes) {
        Ok(text) => OwnedPtr::new(StringBox::from_string(text.to_owned())),
        Err(_) => OwnedPtr::null(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_drop(string_box: OwnedPtr<StringBox>) {
    drop(string_box);
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_get_len(string_box: BorrowedPtr<StringBox>) -> usize {
    string_box.with_ref_ok(|string| string.len()).or_log(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_get_char_count(string_box: BorrowedPtr<StringBox>) -> usize {
    string_box
        .with_ref_ok(|string| string.char_count())
        .or_log(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_get_ptr(string_box: BorrowedPtr<StringBox>) -> *const u8 {
    string_box
        .with_ref_ok(|string| string.as_ptr())
        .or_log(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_char_index_to_byte_range(
    string_ptr: BorrowedPtr<StringBox>,
    index: usize,
    mut range_ptr: BorrowedPtr<Range<usize>>,
) {
    string_ptr
        .with_ref(|string| {
            range_ptr.with_mut_ok(|range| {
                let byte_range = string.char_index_to_byte_range(index);
                range.start = byte_range.start;
                range.end = byte_range.end;
            })
        })
        .log();
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_char_index_to_utf16_range(
    string_box: BorrowedPtr<StringBox>,
    index: usize,
    mut range_ptr: BorrowedPtr<Range<usize>>,
) {
    string_box
        .with_ref(|string| {
            range_ptr.with_mut_ok(|range| {
                let byte_range = string.char_index_to_utf16_range(index);
                range.start = byte_range.start;
                range.end = byte_range.end;
            })
        })
        .log();
}

#[unsafe(no_mangle)]
pub extern "C" fn boxer_string_utf16_position_to_char_index(
    string_box: BorrowedPtr<StringBox>,
    index: usize,
) -> usize {
    string_box
        .with_ref_ok(|string| string.utf16_position_to_char_index(index))
        .or_log(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_buffer_copies_exactly_the_requested_bytes() {
        let mut bytes = [b'A', 0, 0xc3, 0xa9, 0xff];
        let string = unsafe { boxer_string_from_utf8_buffer(bytes.as_ptr(), 4) };
        assert!(!string.is_null());
        bytes[0] = b'B';
        assert_eq!(
            string
                .with_value_ok(|text| text.as_str().to_owned())
                .unwrap(),
            "A\0é"
        );
        assert!(unsafe { boxer_string_from_utf8_buffer(bytes.as_ptr(), bytes.len()) }.is_null());
        assert!(unsafe { boxer_string_from_utf8_buffer(std::ptr::null(), 1) }.is_null());

        let empty = unsafe { boxer_string_from_utf8_buffer(std::ptr::null(), 0) };
        assert!(!empty.is_null());
        assert!(
            empty
                .with_value_ok(|text| text.as_str().is_empty())
                .unwrap()
        );
    }
}
