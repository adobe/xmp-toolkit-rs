// Copyright 2026 Adobe. All rights reserved.
// This file is licensed to you under the Apache License,
// Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)
// or the MIT license (http://opensource.org/licenses/MIT),
// at your option.

// Unless required by applicable law or agreed to in writing,
// this software is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR REPRESENTATIONS OF ANY KIND, either express or
// implied. See the LICENSE-MIT and LICENSE-APACHE files for the
// specific language governing permissions and limitations under
// each license.

// Test case for https://github.com/adobe/xmp-toolkit-rs/issues/294:
// Unsound handling of raw pointers in `xmp_dump_to_string` callback.

use std::{ffi::c_void, ptr};

use crate::ffi::xmp_dump_to_string;

#[test]
fn null_or_empty_buffer() {
    let mut result = "abc".to_owned();
    let s = (&raw mut result).cast::<c_void>();

    // SAFETY: `s` points to a valid `String`. Null and empty buffers are
    // explicitly allowed.
    unsafe {
        assert_eq!(xmp_dump_to_string(s, ptr::null(), 0), 0);
        assert_eq!(xmp_dump_to_string(s, ptr::null(), 5), 0);
        assert_eq!(xmp_dump_to_string(s, b"xyz".as_ptr(), 0), 0);
    }

    assert_eq!(result, "abc");
}

#[test]
fn appends_only_len_bytes() {
    let mut result = "abc".to_owned();
    let s = (&raw mut result).cast::<c_void>();

    // SAFETY: `s` points to a valid `String` and each buffer is at least as
    // long as the stated length.
    unsafe {
        assert_eq!(xmp_dump_to_string(s, b"defgh".as_ptr(), 3), 0);
        assert_eq!(xmp_dump_to_string(s, b"\xff!".as_ptr(), 2), 0);
    }

    assert_eq!(result, "abcdef\u{fffd}!");
}
