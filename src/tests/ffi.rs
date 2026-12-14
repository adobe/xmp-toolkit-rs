// Copyright 2023 Adobe. All rights reserved.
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

mod c_xmp_string {
    use std::ptr;

    use crate::ffi::CXmpString;

    #[test]
    fn null_as_string() {
        let s = CXmpString::from_ptr(ptr::null());
        assert_eq!(s.as_string(), "");
    }

    #[test]
    fn null_map() {
        let s = CXmpString::from_ptr(ptr::null());
        assert_eq!(s.map(|s| s), None);
    }

    #[test]
    fn non_null() {
        // SAFETY: `CXmpStringCopy` returns a copy that `CXmpString` will free
        // when dropped.
        let s = CXmpString::from_ptr(unsafe { crate::ffi::CXmpStringCopy(c"hello".as_ptr()) });

        assert_eq!(s.as_string(), "hello");
        assert_eq!(s.map(|s| s), Some("hello".to_owned()));
    }
}
