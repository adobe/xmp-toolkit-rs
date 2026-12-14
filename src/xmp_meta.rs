// Copyright 2020 Adobe. All rights reserved.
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

use std::{
    ffi::{CStr, CString},
    fmt,
    os::raw::{c_char, c_void},
    path::Path,
    str::FromStr,
};

use crate::{
    ffi::{self, CXmpString},
    xmp_value::xmp_prop,
    IterOptions, OpenFileOptions, XmpDateTime, XmpError, XmpErrorType, XmpFile, XmpIterator,
    XmpProperty, XmpResult, XmpValue,
};

/// Represents the data model of an XMP packet.
///
/// You can create an `XmpMeta` struct by:
/// * Creating an empty struct ([`XmpMeta::new`]).
/// * Reading metadata from a file ([`XmpFile::xmp`]).
/// * Parsing a string containing metadata ([`XmpMeta::from_str`]).
///
/// There are many methods on this struct which allow you to inspect
/// and modify the XMP data model.
///
/// ## Accessing properties
///
/// Many of the methods on this struct allow you to access or modify a
/// **property.** Every property in XMP is identified using two arguments:
///
/// * **`namespace`** may be either a URI or a prefix. If a URI is used, it must
///   have been registered via ([`XmpMeta::register_namespace`]) or be built-in
///   to the XMP Toolkit (see [`xmp_ns`](crate::xmp_ns) for constants you may
///   use in this way). If a prefix is used, it must be a prefix returned after
///   having called [`XmpMeta::register_namespace`]. If both a URI and path
///   prefix are present, they must be corresponding parts of a registered
///   namespace.
/// * **`path`** specifies a path to the property. In the simplest case, this is
///   a simple string identifier within `namespace`, but it can also be a path
///   expression. Must not be an empty string. The first component of a path
///   expression can be a namespace prefix; if so, the prefix must have been
///   registered via [`XmpMeta::register_namespace`].
///
/// ### Debug formatting using C++ XMP Toolkit
///
/// Using traditional `.to_string()` formatting yields
/// debug output from C++ XMP Toolkit:
///
/// ```
/// # use xmp_toolkit::XmpMeta;
/// # use std::str::FromStr;
/// const STRUCT_EXAMPLE: &str = r#"
/// <x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="Adobe XMP Core 7.0-c000 1.000000, 0000/00/00-00:00:00">
/// <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
///     <rdf:Description rdf:about=""
///         xmlns:xmp="http://ns.adobe.com/xap/1.0/"
///         xmlns:xmpRights="http://ns.adobe.com/xap/1.0/rights/"
///         xmlns:Iptc4xmpCore="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/"
///         xmpRights:Marked="True">
///         <Iptc4xmpCore:CreatorContactInfo
///             Iptc4xmpCore:CiAdrPcode="98110"
///             Iptc4xmpCore:CiAdrCtry="US"/>
///     </rdf:Description>
/// </rdf:RDF>
/// </x:xmpmeta>
/// "#;
///
/// let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
///
/// assert_eq!(
///     r###"<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 6.0.0"> <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"> <rdf:Description rdf:about="" xmlns:xmpRights="http://ns.adobe.com/xap/1.0/rights/" xmlns:Iptc4xmpCore="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/"> <xmpRights:Marked>True</xmpRights:Marked> <Iptc4xmpCore:CreatorContactInfo rdf:parseType="Resource"> <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode> <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry> </Iptc4xmpCore:CreatorContactInfo> </rdf:Description> </rdf:RDF> </x:xmpmeta>"###,
///     m.to_string(),
/// );
/// ```
///
/// ### Debug formatting using Rust-style formatting
///
/// Using alternate formatting `fmt!("{xmp:#}")"` yields `to_string()`
/// debug output with more Rust-like formatting:
///
/// ```
/// # use xmp_toolkit::XmpMeta;
/// # use std::str::FromStr;
/// const STRUCT_EXAMPLE: &str = r#"
/// <x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="Adobe XMP Core 7.0-c000 1.000000, 0000/00/00-00:00:00">
/// <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
///     <rdf:Description rdf:about=""
///         xmlns:xmp="http://ns.adobe.com/xap/1.0/"
///         xmlns:xmpRights="http://ns.adobe.com/xap/1.0/rights/"
///         xmlns:Iptc4xmpCore="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/"
///         xmpRights:Marked="True">
///         <Iptc4xmpCore:CreatorContactInfo
///             Iptc4xmpCore:CiAdrPcode="98110"
///             Iptc4xmpCore:CiAdrCtry="US"/>
///     </rdf:Description>
/// </rdf:RDF>
/// </x:xmpmeta>
/// "#;
///
/// let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
///
/// assert_eq!(
///     r###"XmpMeta {
///     @name: "",
///     xmpRights: schema {
///         @ns: "http://ns.adobe.com/xap/1.0/rights/",
///         Marked: "True",
///     },
///     Iptc4xmpCore: schema {
///         @ns: "http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/",
///         CreatorContactInfo: struct {
///             CiAdrPcode: "98110",
///             CiAdrCtry: "US",
///         },
///     },
/// }"###,
///     format!("{m:#}"),
/// );
/// ```
pub struct XmpMeta {
    pub(crate) m: Option<*mut ffi::CXmpMeta>,
}

impl Drop for XmpMeta {
    fn drop(&mut self) {
        if let Some(m) = self.m {
            unsafe {
                ffi::CXmpMetaDrop(m);
            }
        }
    }
}

impl XmpMeta {
    /// Special index value which references the last item in an array,
    /// regardless of the array index.
    pub const LAST_ITEM: i32 = -1;

    /// Creates a new, empty metadata struct.
    ///
    /// An error result from this function is unlikely but possible
    /// if, for example, the C++ XMP Toolkit fails to initialize or
    /// reports an out-of-memory condition.
    pub fn new() -> XmpResult<Self> {
        let mut err = ffi::CXmpError::default();
        let m = unsafe { ffi::CXmpMetaNew(&mut err) };
        XmpError::raise_from_c(&err)?;

        Ok(Self { m: Some(m) })
    }

    /// Use only for testing. Simulates failure to initialize
    /// C++ XMP Toolkit.
    #[allow(dead_code)] // used only in test code
    pub(crate) fn new_fail() -> Self {
        Self { m: None }
    }

    /// Reads the XMP from a file without keeping the file open.
    ///
    /// This is a convenience function for read-only workflows.
    ///
    /// ## Arguments
    ///
    /// * `path`: Path to the file to be read
    pub fn from_file<P: AsRef<Path>>(path: P) -> XmpResult<Self> {
        let mut f = XmpFile::new()?;
        f.open_file(path, OpenFileOptions::default().only_xmp())?;

        f.xmp().ok_or_else(|| XmpError {
            error_type: XmpErrorType::Unavailable,
            debug_message: "No XMP in file".to_owned(),
        })
    }

    /// Registers a namespace URI with a suggested prefix.
    ///
    /// If the URI is not registered but the suggested prefix
    /// is in use, a unique prefix is created from the suggested one.
    /// The actual registered prefix is returned. It is not an error
    /// if the URI is already registered, regardless of the prefix.
    ///
    /// **IMPORTANT:** Namespace registrations are global state in
    /// the C++ XMP Toolkit and not related to any single data model.
    /// For this reason, the corresponding function (i.e. to unregister
    /// a namespace) is not provided.
    ///
    /// ## Arguments
    ///
    /// * `namespace_uri`: The URI for the namespace. Must be a valid XML URI.
    ///
    /// * `suggested_prefix`: The suggested prefix to be used if the URI is not
    ///   yet registered. Must be a valid XML name.
    ///
    /// Returns the prefix actually registered for this URI.
    pub fn register_namespace(namespace_uri: &str, suggested_prefix: &str) -> XmpResult<String> {
        let c_ns = CString::new(namespace_uri).unwrap_or_default();
        let c_sp = CString::new(suggested_prefix).unwrap_or_default();

        unsafe {
            let mut err = ffi::CXmpError::default();

            let result = CXmpString::from_ptr(ffi::CXmpMetaRegisterNamespace(
                &mut err,
                c_ns.as_ptr(),
                c_sp.as_ptr(),
            ));

            XmpError::raise_from_c(&err)?;

            Ok(result.as_string())
        }
    }

    /// Returns the prefix for a registered namespace URI if it exists.
    ///
    /// **IMPORTANT:** Namespace registrations are global state in
    /// the C++ XMP Toolkit and not related to any single data model.
    ///
    /// ## Arguments
    ///
    /// * `namespace_uri`: The URI for the namespace. Must be a valid XML URI.
    pub fn namespace_prefix(namespace_uri: &str) -> Option<String> {
        let c_ns = CString::new(namespace_uri).unwrap_or_default();

        unsafe {
            let mut err = ffi::CXmpError::default();

            let result =
                CXmpString::from_ptr(ffi::CXmpMetaGetNamespacePrefix(&mut err, c_ns.as_ptr()));

            result.map(|s| s)
        }
    }

    /// Returns the URL for a registered namespace prefix if it exists.
    ///
    /// **IMPORTANT:** Namespace registrations are global state in
    /// the C++ XMP Toolkit and not related to any single data model.
    ///
    /// ## Arguments
    ///
    /// * `namespace_prefix`: The prefix for the namespace.
    pub fn namespace_uri(namespace_prefix: &str) -> Option<String> {
        let c_prefix = CString::new(namespace_prefix).unwrap_or_default();

        unsafe {
            let mut err = ffi::CXmpError::default();

            let result =
                CXmpString::from_ptr(ffi::CXmpMetaGetNamespaceURI(&mut err, c_prefix.as_ptr()));

            result.map(|s| s)
        }
    }

    /// Returns a list of registered namespaces as a string.
    ///
    /// Intended for debugging/logging use.
    ///
    /// **IMPORTANT:** Namespace registrations are global state in
    /// the C++ XMP Toolkit and not related to any single data model.
    pub fn debug_dump_namespaces() -> String {
        let mut result = String::default();

        // SAFETY: `result` outlives this call and is not otherwise accessed
        // until it returns. C++ XMP Toolkit only invokes the callback during
        // this call, and always with a buffer that is valid for the length it
        // passes.
        unsafe {
            ffi::CXmpDumpNamespaces((&raw mut result).cast::<c_void>(), ffi::xmp_dump_to_string);
        }

        result
    }

    /// Returns `true` if the metadata block contains a property by this name.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `false` in such cases.
    pub fn contains_property(&self, namespace: &str, path: &str) -> bool {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let r = unsafe { ffi::CXmpMetaDoesPropertyExist(m, c_ns.as_ptr(), c_name.as_ptr()) };
            r != 0
        } else {
            false
        }
    }

    /// Returns `true` if the metadata block contains a struct field by this
    /// name.
    ///
    /// ## Arguments
    ///
    /// * `struct_ns` and `struct_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `false` in such cases.
    pub fn contains_struct_field(
        &self,
        struct_ns: &str,
        struct_path: &str,
        field_ns: &str,
        field_name: &str,
    ) -> bool {
        if let Some(m) = self.m {
            let c_struct_ns = CString::new(struct_ns).unwrap_or_default();
            let c_struct_name = CString::new(struct_path).unwrap_or_default();
            let c_field_ns = CString::new(field_ns).unwrap_or_default();
            let c_field_name = CString::new(field_name).unwrap_or_default();

            unsafe {
                ffi::CXmpMetaDoesStructFieldExist(
                    m,
                    c_struct_ns.as_ptr(),
                    c_struct_name.as_ptr(),
                    c_field_ns.as_ptr(),
                    c_field_name.as_ptr(),
                ) != 0
            }
        } else {
            false
        }
    }

    /// Returns `true` if the metadata block contains the named qualifier.
    ///
    /// ## Arguments
    ///
    /// * `prop_ns` and `prop_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `qual` and `qual_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `false` in such cases.
    pub fn contains_qualifier(
        &self,
        prop_ns: &str,
        prop_path: &str,
        qual_ns: &str,
        qual_name: &str,
    ) -> bool {
        if let Some(m) = self.m {
            let c_prop_ns = CString::new(prop_ns).unwrap_or_default();
            let c_prop_name = CString::new(prop_path).unwrap_or_default();
            let c_qual_ns = CString::new(qual_ns).unwrap_or_default();
            let c_qual_name = CString::new(qual_name).unwrap_or_default();

            unsafe {
                ffi::CXmpMetaDoesQualifierExist(
                    m,
                    c_prop_ns.as_ptr(),
                    c_prop_name.as_ptr(),
                    c_qual_ns.as_ptr(),
                    c_qual_name.as_ptr(),
                ) != 0
            }
        } else {
            false
        }
    }

    /// Gets a simple string property value.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    pub fn property(&self, namespace: &str, path: &str) -> Option<XmpValue<String>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                CXmpString::from_ptr(ffi::CXmpMetaGetProperty(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut options,
                ))
                .map(|value| XmpValue { value, options })
            }
        } else {
            None
        }
    }

    /// Creates an iterator for an array property value.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    pub fn property_array(&self, namespace: &str, path: &str) -> ArrayProperty<'_> {
        ArrayProperty {
            meta: self,
            ns: CString::new(namespace).unwrap_or_default(),
            name: CString::new(path).unwrap_or_default(),
            index: 0,
        }
    }

    /// Gets a simple property value and interprets it as a bool.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    ///
    /// If the value can not be parsed as a boolean (for example, it is
    /// an unrecognizable string), the function will return `None`.
    pub fn property_bool(&self, namespace: &str, path: &str) -> Option<XmpValue<bool>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut value = false;
            let mut err = ffi::CXmpError::default();

            unsafe {
                if ffi::CXmpMetaGetProperty_Bool(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut value,
                    &mut options,
                ) {
                    Some(XmpValue { value, options })
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    /// Gets a simple property value and interprets it as a 32-bit integer.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    ///
    /// If the value can not be parsed as a number, the function will
    /// return `None`.
    pub fn property_i32(&self, namespace: &str, path: &str) -> Option<XmpValue<i32>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut value: i32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                if ffi::CXmpMetaGetProperty_Int(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut value,
                    &mut options,
                ) {
                    Some(XmpValue { value, options })
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    /// Gets a simple property value and interprets it as a 64-bit integer.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    ///
    /// If the value can not be parsed as a number, the function will
    /// return `None`.
    pub fn property_i64(&self, namespace: &str, path: &str) -> Option<XmpValue<i64>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut value: i64 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                if ffi::CXmpMetaGetProperty_Int64(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut value,
                    &mut options,
                ) {
                    Some(XmpValue { value, options })
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    /// Gets a simple property value and interprets it as a 64-bit float.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    ///
    /// If the value can not be parsed as a number, the function will
    /// return `None`. Note that ratio values, such as those found in
    /// TIFF and Exif blocks, are not parsed.
    pub fn property_f64(&self, namespace: &str, path: &str) -> Option<XmpValue<f64>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut value: f64 = 0.0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                if ffi::CXmpMetaGetProperty_Float(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut value,
                    &mut options,
                ) {
                    Some(XmpValue { value, options })
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    /// Gets a simple property value and interprets it as a date/time value.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    ///
    /// If the value can not be parsed as a date (for example, it is
    /// an unrecognizable string), the function will return `None`.
    pub fn property_date(&self, namespace: &str, path: &str) -> Option<XmpValue<XmpDateTime>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();

            let mut options: u32 = 0;
            let mut value = ffi::CXmpDateTime::default();
            let mut err = ffi::CXmpError::default();

            unsafe {
                if ffi::CXmpMetaGetProperty_Date(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &mut value,
                    &mut options,
                ) {
                    Some(XmpValue {
                        value: XmpDateTime::from_ffi(&value),
                        options,
                    })
                } else {
                    None
                }
            }
        } else {
            None
        }
    }

    /// Gets a field value from within an nested structure.
    ///
    /// ## Arguments
    ///
    /// * `struct_ns` and `struct_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    pub fn struct_field(
        &self,
        struct_ns: &str,
        struct_path: &str,
        field_ns: &str,
        field_name: &str,
    ) -> Option<XmpValue<String>> {
        if let Some(m) = self.m {
            let c_struct_ns = CString::new(struct_ns).unwrap_or_default();
            let c_struct_name = CString::new(struct_path).unwrap_or_default();
            let c_field_ns = CString::new(field_ns).unwrap_or_default();
            let c_field_name = CString::new(field_name).unwrap_or_default();

            let mut options: u32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                CXmpString::from_ptr(ffi::CXmpMetaGetStructField(
                    m,
                    &mut err,
                    c_struct_ns.as_ptr(),
                    c_struct_name.as_ptr(),
                    c_field_ns.as_ptr(),
                    c_field_name.as_ptr(),
                    &mut options,
                ))
                .map(|value| XmpValue { value, options })
            }
        } else {
            None
        }
    }

    /// Creates or sets a property value.
    ///
    /// This is the simplest property setter. Use it for top-level
    /// simple properties.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value. To create an empty struct or array, use an
    ///   empty string with the corresponding flag set.
    pub fn set_property(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<String>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let c_value = CString::new(new_value.value.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    value_ptr(new_value, &c_value),
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates or sets a property value using a bool value.
    ///
    /// Since XMP only stores strings, the bool value will be converted to
    /// a string (`"True"` or `"False"`) as part of this operation.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value.
    pub fn set_property_bool(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<bool>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty_Bool(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    new_value.value,
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates or sets a property value using a 32-bit integer value.
    ///
    /// Since XMP only stores strings, the integer value will be converted to
    /// a string as part of this operation.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value.
    pub fn set_property_i32(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<i32>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty_Int(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    new_value.value,
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates or sets a property value using a 64-bit integer value.
    ///
    /// Since XMP only stores strings, the integer value will be converted to
    /// a string as part of this operation.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value.
    pub fn set_property_i64(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<i64>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty_Int64(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    new_value.value,
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates or sets a property value using a 64-bit floating-point value.
    ///
    /// Since XMP only stores strings, the float value will be converted to
    /// a string as part of this operation.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value.
    pub fn set_property_f64(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<f64>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty_Float(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    new_value.value,
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates or sets a property value using an [`XmpDateTime`] structure.
    ///
    /// Since XMP only stores strings, the date/time will be converted to
    /// ISO 8601 format as part of this operation.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `new_value`: The new value.
    pub fn set_property_date(
        &mut self,
        namespace: &str,
        path: &str,
        new_value: &XmpValue<XmpDateTime>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetProperty_Date(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    &new_value.value.as_ffi(),
                    new_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Deletes an XMP subtree rooted at a given property.
    ///
    /// It is not an error if the qualifier does not exist.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    pub fn delete_property(&mut self, namespace: &str, path: &str) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_name = CString::new(path)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaDeleteProperty(m, &mut err, c_ns.as_ptr(), c_name.as_ptr());
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Provides access to items within an array.
    ///
    /// Use `XmpMeta::compose_array_item_path` to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `array_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `item_index`: Index into the array. **IMPORTANT:** Indices in XMP are
    ///   1-based, unlike Rust where indices are typically 0-based.  Use
    ///   [`XmpMeta::LAST_ITEM`] to specify the last existing array item.
    pub fn array_item(
        &self,
        namespace: &str,
        array_name: &str,
        item_index: i32,
    ) -> Option<XmpValue<String>> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_array_name = CString::new(array_name).unwrap_or_default();

            let mut options: u32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                CXmpString::from_ptr(ffi::CXmpMetaGetArrayItem(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_array_name.as_ptr(),
                    item_index,
                    &mut options,
                ))
                .map(|value| XmpValue { value, options })
            }
        } else {
            None
        }
    }

    /// Creates or sets the value of an item within an array.
    ///
    /// Items are accessed by an integer index, where the first item has
    /// index 1. This function creates the item if necessary, but the array
    /// itself must already exist. Use [`XmpMeta::append_array_item`] to
    /// create arrays. A new item is automatically appended if the index is
    /// the array size plus 1.
    ///
    /// Use `XmpMeta::compose_array_item_path` to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `array_name`: See [Accessing
    ///   properties](#accessing-properties). NOTE: `array_name` is an
    ///   `XmpValue<String>` which contains any necessary flags for the array.
    /// * `item_placement`: Describes where to place the new item. See
    ///   [`ItemPlacement`].
    /// * `item_value`: Contains value and flags for the item to be added to the
    ///   array. To create an empty struct or array, use an empty string with
    ///   the corresponding flag set.
    pub fn set_array_item(
        &mut self,
        namespace: &str,
        array_name: &str,
        item_placement: ItemPlacement,
        item_value: &XmpValue<String>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_array_name = CString::new(array_name)?;
            let c_item_value = CString::new(item_value.value.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            let mut options = item_value.options;
            let item_index = match item_placement {
                ItemPlacement::InsertAfterIndex(index) => {
                    options |= 0x8000;
                    index
                }
                ItemPlacement::InsertBeforeIndex(index) => {
                    options |= 0x4000;
                    index
                }
                ItemPlacement::ReplaceItemAtIndex(index) => index,
            };

            unsafe {
                ffi::CXmpMetaSetArrayItem(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_array_name.as_ptr(),
                    item_index,
                    value_ptr(item_value, &c_item_value),
                    options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Adds an item to an array, creating the array if necessary.
    ///
    /// This function simplifies construction of an array by not requiring
    /// that you pre-create an empty array. The array that is assigned is
    /// created automatically if it does not yet exist. If the array exists,
    /// it must have the form specified by the flags on `array_name`.
    ///
    /// Each call appends a new item to the array.
    ///
    /// Use [`XmpMeta::compose_array_item_path`] to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `array_name`: See [Accessing
    ///   properties](#accessing-properties). NOTE: `array_name` is an
    ///   `XmpValue<String>` which contains any necessary flags for the array.
    /// * `item_value`: Contains value and flags for the item to be added to the
    ///   array. To append an empty struct or array, use an empty string with
    ///   the corresponding flag set.
    ///
    /// ## Example
    ///
    /// Append a struct to an array, then set a field in that struct:
    ///
    /// ```
    /// # use xmp_toolkit::{XmpMeta, XmpResult, XmpValue};
    /// # fn main() -> XmpResult<()> {
    /// const NS: &str = "http://example.com/ns/";
    /// XmpMeta::register_namespace(NS, "ex")?;
    ///
    /// let mut m = XmpMeta::new()?;
    ///
    /// m.append_array_item(
    ///     NS,
    ///     &XmpValue::from("items").set_is_array(true),
    ///     &XmpValue::from("").set_is_struct(true),
    /// )?;
    ///
    /// let item = XmpMeta::compose_array_item_path(NS, "items", 1)?;
    /// m.set_struct_field(NS, &item, NS, "filePath", &"clap.wav".into())?;
    ///
    /// assert_eq!(
    ///     m.struct_field(NS, &item, NS, "filePath").unwrap().value,
    ///     "clap.wav"
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn append_array_item(
        &mut self,
        namespace: &str,
        array_name: &XmpValue<String>,
        item_value: &XmpValue<String>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_array_name = CString::new(array_name.value.as_bytes())?;
            let c_item_value = CString::new(item_value.value.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaAppendArrayItem(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_array_name.as_ptr(),
                    array_name.options,
                    value_ptr(item_value, &c_item_value),
                    item_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Deletes an XMP subtree rooted at a given array item.
    ///
    /// It is not an error if the array item does not exist. Use
    /// [`XmpMeta::compose_array_item_path`] to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `array_name`: See [Accessing
    ///   properties](#accessing-properties). NOTE: `array_name` is an
    ///   `XmpValue<String>` which contains any necessary flags for the array.
    /// * `item_index`: The index of the desired item. Use
    ///   [`XmpMeta::LAST_ITEM`] to specify the last existing array item.
    ///   **IMPORTANT:** Indices in XMP are 1-based, not zero-based as in most
    ///   of Rust.
    pub fn delete_array_item(
        &mut self,
        namespace: &str,
        array_name: &str,
        item_index: i32,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace)?;
            let c_array_name = CString::new(array_name)?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaDeleteArrayItem(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_array_name.as_ptr(),
                    item_index,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Reports the number of items currently defined in an array.
    ///
    /// ## Arguments
    ///
    /// * `array_ns` and `array_name`: See [Accessing
    ///   properties](#accessing-properties).
    ///
    /// If any error occurs (for instance, the array does not exist),
    /// this function will return 0.
    pub fn array_len(&self, array_ns: &str, array_name: &str) -> usize {
        let mut result: u32 = 0;

        if let Some(m) = self.m {
            let c_array_ns = CString::new(array_ns).unwrap_or_default();
            let c_array_name = CString::new(array_name.as_bytes()).unwrap_or_default();
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaCountArrayItems(
                    m,
                    &mut err,
                    c_array_ns.as_ptr(),
                    c_array_name.as_ptr(),
                    &mut result,
                );
            }
        }

        result as usize
    }

    /// Creates or sets the value of a field within a nested structure,
    /// using a string value.
    ///
    /// Use this function to set a value within an existing structure,
    /// create a new field within an existing structure, or create an
    /// empty structure of any depth. If you set a field in a structure
    /// that does not exist, the structure is automatically created.
    ///
    /// Use [`XmpMeta::compose_struct_field_path`] to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `struct_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    /// * `item_value`: Contains value and flags for the item to be added to the
    ///   struct. To create an empty struct or array, use an empty string with
    ///   the corresponding flag set.
    pub fn set_struct_field(
        &mut self,
        namespace: &str,
        struct_name: &str,
        field_ns: &str,
        field_name: &str,
        item_value: &XmpValue<String>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_struct_ns = CString::new(namespace)?;
            let c_struct_name = CString::new(struct_name.as_bytes())?;
            let c_field_ns = CString::new(field_ns)?;
            let c_field_name = CString::new(field_name.as_bytes())?;
            let c_item_value = CString::new(item_value.value.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetStructField(
                    m,
                    &mut err,
                    c_struct_ns.as_ptr(),
                    c_struct_name.as_ptr(),
                    c_field_ns.as_ptr(),
                    c_field_name.as_ptr(),
                    value_ptr(item_value, &c_item_value),
                    item_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Deletes an XMP subtree rooted at a given struct field.
    ///
    /// It is not an error if the field does not exist.
    ///
    /// Use [`XmpMeta::compose_struct_field_path`] to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `struct_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    pub fn delete_struct_field(
        &mut self,
        namespace: &str,
        struct_name: &str,
        field_ns: &str,
        field_name: &str,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_struct_ns = CString::new(namespace)?;
            let c_struct_name = CString::new(struct_name.as_bytes())?;
            let c_field_ns = CString::new(field_ns)?;
            let c_field_name = CString::new(field_name.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaDeleteStructField(
                    m,
                    &mut err,
                    c_struct_ns.as_ptr(),
                    c_struct_name.as_ptr(),
                    c_field_ns.as_ptr(),
                    c_field_name.as_ptr(),
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Provides access to a qualifier attached to a property.
    ///
    /// ## Arguments
    ///
    /// * `prop_ns` and `prop_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `qual_ns` and `qual_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    pub fn qualifier(
        &self,
        prop_ns: &str,
        prop_path: &str,
        qual_ns: &str,
        qual_name: &str,
    ) -> Option<XmpValue<String>> {
        if let Some(m) = self.m {
            let c_prop_ns = CString::new(prop_ns).unwrap_or_default();
            let c_prop_name = CString::new(prop_path).unwrap_or_default();
            let c_qual_ns = CString::new(qual_ns).unwrap_or_default();
            let c_qual_name = CString::new(qual_name).unwrap_or_default();

            let mut options: u32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                CXmpString::from_ptr(ffi::CXmpMetaGetQualifier(
                    m,
                    &mut err,
                    c_prop_ns.as_ptr(),
                    c_prop_name.as_ptr(),
                    c_qual_ns.as_ptr(),
                    c_qual_name.as_ptr(),
                    &mut options,
                ))
                .map(|value| XmpValue { value, options })
            }
        } else {
            None
        }
    }

    /// Creates or sets a qualifier attached to a property.
    ///
    /// Use this to set a value for an existing qualifier, or create a new
    /// qualifier.
    ///
    /// Use [`XmpMeta::compose_qualifier_path`] to create a complex path.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `prop_name`: See [Accessing
    ///   properties](#accessing-properties). The name of the property to which
    ///   the qualifier is attached.
    /// * `qual_ns` and `qual_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.) Specifies the qualifier.
    /// * `qual_value`: Contains value and flags for the qualifier to be added
    ///   to the property. To create an empty struct or array, use an empty
    ///   string with the corresponding flag set.
    pub fn set_qualifier(
        &mut self,
        namespace: &str,
        prop_name: &str,
        qual_ns: &str,
        qual_name: &str,
        qual_value: &XmpValue<String>,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_struct_ns = CString::new(namespace)?;
            let c_prop_name = CString::new(prop_name.as_bytes())?;
            let c_qual_ns = CString::new(qual_ns)?;
            let c_qual_name = CString::new(qual_name.as_bytes())?;
            let c_qual_value = CString::new(qual_value.value.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetQualifier(
                    m,
                    &mut err,
                    c_struct_ns.as_ptr(),
                    c_prop_name.as_ptr(),
                    c_qual_ns.as_ptr(),
                    c_qual_name.as_ptr(),
                    value_ptr(qual_value, &c_qual_value),
                    qual_value.options,
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Deletes an XMP subtree rooted at a given qualifier.
    ///
    /// It is not an error if the qualifier does not exist.
    ///
    /// ## Arguments
    ///
    /// * `prop_ns` and `prop_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `qual_ns` and `qual_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    pub fn delete_qualifier(
        &mut self,
        prop_ns: &str,
        prop_name: &str,
        qual_ns: &str,
        qual_name: &str,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_prop_ns = CString::new(prop_ns)?;
            let c_prop_name = CString::new(prop_name.as_bytes())?;
            let c_qual_ns = CString::new(qual_ns)?;
            let c_qual_name = CString::new(qual_name.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaDeleteQualifier(
                    m,
                    &mut err,
                    c_prop_ns.as_ptr(),
                    c_prop_name.as_ptr(),
                    c_qual_ns.as_ptr(),
                    c_qual_name.as_ptr(),
                );
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Retrieves information about a selected item from an alt-text array.
    ///
    /// Localized text properties are stored in alt-text arrays. They allow
    /// multiple concurrent localizations of a property value, for example a
    /// document title or copyright in several languages. These functions
    /// provide convenient support for localized text properties, including a
    /// number of special and obscure aspects. The most important aspect of
    /// these functions is that they select an appropriate array item based on
    /// one or two RFC 3066 language tags. One of these languages, the
    /// "specific" language, is preferred and selected if there is an exact
    /// match. For many languages it is also possible to define a "generic"
    /// language that can be used if there is no specific language match. The
    /// generic language must be a valid RFC 3066 primary subtag, or the empty
    /// string.
    ///
    /// For example, a specific language of `en-US` should be used in the US,
    /// and a specific language of `en-UK` should be used in England. It is also
    /// appropriate to use `en` as the generic language in each case. If a US
    /// document goes to England, the `en-US` title is selected by using the
    /// `en` generic language and the `en-UK` specific language.
    ///
    /// It is considered poor practice, but allowed, to pass a specific language
    /// that is just an RFC 3066 primary tag. For example `en` is not a good
    /// specific language, it should only be used as a generic language. Passing
    /// `i` or `x` as the generic language is also considered poor practice but
    /// allowed.
    ///
    /// Advice from the W3C about the use of RFC 3066 language tags can be found
    /// at <https://www.w3.org/International/articles/language-tags/>.
    ///
    /// **Note:** RFC 3066 language tags must be treated in a case insensitive
    /// manner. The XMP Toolkit does this by normalizing their capitalization:
    ///
    /// * The primary subtag is lower case, the suggested practice of ISO 639.
    /// * All 2-letter secondary subtags are upper case, the suggested practice
    ///   of ISO 3166.
    /// * All other subtags are lower case. The XMP specification defines an
    ///   artificial language, `x-default`, that is used to explicitly denote a
    ///   default item in an alt-text array. The XMP toolkit normalizes alt-text
    ///   arrays such that the x-default item is the first item. The
    ///   [`XmpMeta::set_localized_text`] function has several special features
    ///   related to the `x-default` item. See its description for details. The
    ///   array item is selected according to these rules:
    /// * Look for an exact match with the specific language.
    /// * If a generic language is given, look for a partial match.
    /// * Look for an `x-default` item.
    /// * Choose the first item.
    ///
    /// A partial match with the generic language is where the start of the
    /// item's language matches the generic string and the next character is
    /// `-`. An exact match is also recognized as a degenerate case.
    ///
    /// You can pass `x-default` as the specific language. In this case,
    /// selection of an `x-default` item is an exact match by the first rule,
    /// not a selection by the 3rd rule. The last 2 rules are fallbacks used
    /// when the specific and generic languages fail to produce a match.
    ///
    /// ## Arguments
    ///
    /// * `namespace` and `path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `generic_lang`: The name of the generic language as an RFC 3066
    ///   primary subtag. Can be `None` or the empty string if no generic
    ///   language is wanted.
    /// * `specific_lang`: The name of the specific language as an RFC 3066 tag,
    ///   or `x-default`. Must not be an empty string.
    ///
    /// ## Return value
    ///
    /// If a suitable match is found, returns `Some(XmpValue<String>, String)`
    /// where the second string is the actual language that was matched.
    ///
    /// ## Error handling
    ///
    /// Any errors (for instance, empty or invalid namespace or property name)
    /// are ignored; the function will return `None` in such cases.
    pub fn localized_text(
        &self,
        namespace: &str,
        path: &str,
        generic_lang: Option<&str>,
        specific_lang: &str,
    ) -> Option<(XmpValue<String>, String)> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();
            let c_generic_lang = generic_lang.map(|s| CString::new(s).unwrap_or_default());
            let c_specific_lang = CString::new(specific_lang).unwrap_or_default();

            let mut options: u32 = 0;
            let mut err = ffi::CXmpError::default();

            unsafe {
                let mut c_actual_lang: *const c_char = std::ptr::null_mut();

                CXmpString::from_ptr(ffi::CXmpMetaGetLocalizedText(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    c_generic_lang
                        .as_ref()
                        .map_or(std::ptr::null(), |lang| lang.as_ptr()),
                    c_specific_lang.as_ptr(),
                    &mut c_actual_lang,
                    &mut options,
                ))
                .map(|value| {
                    (
                        XmpValue { value, options },
                        CXmpString::from_ptr(c_actual_lang).as_string(),
                    )
                })
            }
        } else {
            None
        }
    }

    /// Modifies the value of a selected item in an alt-text array using a
    /// string object.
    ///
    /// Creates an appropriate array item if necessary, and handles special
    /// cases for the `x-default` item.
    ///
    /// The array item is selected according to these rules:
    ///
    /// * Look for an exact match with the specific language.
    /// * If a generic language is given, look for a partial match.
    /// * Look for an `x-default` item.
    /// * Choose the first item.
    ///
    /// A partial match with the generic language is where the start of the
    /// item's language matches the generic string and the next character is
    /// `-`. An exact match is also recognized as a degenerate case.
    ///
    /// You can pass `x-default` as the specific language. In this case,
    /// selection of an `x-default` item is an exact match by the first rule,
    /// not a selection by the 3rd rule. The last 2 rules are fallbacks used
    /// when the specific and generic languages fail to produce a match.
    ///
    /// Item values are modified according to these rules:
    ///
    /// * If the selected item is from a match with the specific language, the
    ///   value of that item is modified. If the existing value of that item
    ///   matches the existing value of the `x-default` item, the `x-default`
    ///   item is also modified. If the array only has 1 existing item (which is
    ///   not `x-default`), an `x-default` item is added with the given value.
    /// * If the selected item is from a match with the generic language and
    ///   there are no other generic matches, the value of that item is
    ///   modified. If the existing value of that item matches the existing
    ///   value of the `x-default` item, the `x-default` item is also modified.
    ///   If the array only has 1 existing item (which is not `x-default`), an
    ///   `x-default` item is added with the given value.
    /// * If the selected item is from a partial match with the generic language
    ///   and there are other partial matches, a new item is created for the
    ///   specific language. The `x-default` item is not modified.
    /// * If the selected item is from the last 2 rules then a new item is
    ///   created for the specific language. If the array only had an
    ///   `x-default` item, the `x-default` item is also modified. If the array
    ///   was empty, items are created for the specific language and
    ///   `x-default`.
    pub fn set_localized_text(
        &mut self,
        namespace: &str,
        path: &str,
        generic_lang: Option<&str>,
        specific_lang: &str,
        item_value: &str,
    ) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_ns = CString::new(namespace).unwrap_or_default();
            let c_name = CString::new(path).unwrap_or_default();
            let c_generic_lang = generic_lang.map(|s| CString::new(s).unwrap_or_default());
            let c_specific_lang = CString::new(specific_lang).unwrap_or_default();
            let c_item_value = CString::new(item_value).unwrap_or_default();

            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetLocalizedText(
                    m,
                    &mut err,
                    c_ns.as_ptr(),
                    c_name.as_ptr(),
                    c_generic_lang
                        .as_ref()
                        .map_or(std::ptr::null(), |lang| lang.as_ptr()),
                    c_specific_lang.as_ptr(),
                    c_item_value.as_ptr(),
                    0,
                );
            };

            XmpError::raise_from_c(&err)?;
            Ok(())
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Composes the path expression for an item in an array.
    ///
    /// ## Arguments
    ///
    /// * `array_ns` and `array_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `item_index`: The index of the desired item. Use
    ///   [`XmpMeta::LAST_ITEM`] to specify the last existing array item.
    ///   **IMPORTANT:** Indices in XMP are 1-based, not zero-based as in most
    ///   of Rust.
    ///
    /// ## Return value
    ///
    /// If successful, the returned string is in the form
    /// `array_name[array_index]`.
    pub fn compose_array_item_path(
        array_ns: &str,
        array_path: &str,
        index: i32,
    ) -> XmpResult<String> {
        let c_array_ns = CString::new(array_ns).unwrap_or_default();
        let c_array_name = CString::new(array_path).unwrap_or_default();

        let mut err = ffi::CXmpError::default();

        unsafe {
            let result = CXmpString::from_ptr(ffi::CXmpMetaComposeArrayItemPath(
                &mut err,
                c_array_ns.as_ptr(),
                c_array_name.as_ptr(),
                index,
            ));

            XmpError::raise_from_c(&err)?;
            Ok(result.as_string())
        }
    }

    /// Composes the path expression to select an alternate item by language.
    ///
    /// Path syntax allows two forms of "content addressing" to select an item
    /// in an array of alternatives. The form used in this function lets you
    /// select an item in an alt-text array based on the value of its
    /// `xml:lang` qualifier. The other form of content addressing is shown
    /// in [`XmpMeta::compose_field_selector`].
    ///
    /// ## Arguments
    ///
    /// * `schema_ns` and `array_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `lang_name`: The RFC 3066 code for the desired language.
    ///
    /// ## Return
    ///
    /// If successful, the returned string is in the form
    /// `schema_ns:array_name[@xml:lang='lang_name']`, where `schema_ns` is the
    /// prefix for the schema namespace.
    ///
    /// This function provides a path expression that is explicitly and only for
    /// a specific language. In most cases,
    /// [`XmpMeta::set_localized_text`] and [`XmpMeta::localized_text`] are
    /// preferred, because they provide extra logic to choose the appropriate
    /// language and maintain consistency with the `x-default` value.
    pub fn compose_lang_selector(
        schema_ns: &str,
        array_name: &str,
        lang_name: &str,
    ) -> XmpResult<String> {
        let c_schema_ns = CString::new(schema_ns).unwrap_or_default();
        let c_array_name = CString::new(array_name).unwrap_or_default();
        let c_lang_name = CString::new(lang_name).unwrap_or_default();

        let mut err = ffi::CXmpError::default();

        unsafe {
            let result = CXmpString::from_ptr(ffi::CXmpMetaComposeLangSelector(
                &mut err,
                c_schema_ns.as_ptr(),
                c_array_name.as_ptr(),
                c_lang_name.as_ptr(),
            ));

            XmpError::raise_from_c(&err)?;
            Ok(result.as_string())
        }
    }

    /// Composes a path expression to select an alternate item by a field's
    /// value.
    ///
    /// Path syntax allows two forms of "content addressing" to select an item
    /// in an array of alternatives. The form used in this function lets you
    /// select an item in an array of structs based on the value of one of the
    /// fields in the structs. The other form of content addressing is shown in
    /// [`XmpMeta::compose_lang_selector`].
    ///
    /// ## Arguments
    ///
    /// * `schema_ns` and `struct_name`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name`: See [Accessing
    ///   properties](#accessing-properties) again.
    /// * `field_value`: The desired value of the field, specified as a string
    ///   object.
    ///
    /// ## Example
    ///
    /// Consider a simple struct that has two fields, the name of a city and the
    /// URI of an FTP site in that city. Use this to create an array of download
    /// alternatives. You can show the user a popup built from the values of the
    /// city fields, then get the corresponding URI as follows:
    ///
    /// ```
    /// use xmp_toolkit::{XmpMeta, XmpResult};
    ///
    /// # fn main() -> XmpResult<()> {
    /// XmpMeta::register_namespace("ns:struct_example/", "struct")?;
    /// XmpMeta::register_namespace("ns:field_example/", "field")?;
    ///
    /// let meta = XmpMeta::default();
    ///
    /// let path = XmpMeta::compose_field_selector(
    ///     "ns:struct_example/",
    ///     "Downloads",
    ///     "ns:field_example/",
    ///     "City",
    ///     Some("Seattle"),
    /// )?;
    /// assert_eq!(path, "Downloads[field:City=\"Seattle\"]");
    ///
    /// println!(
    ///     "field {} exists: {}",
    ///     path,
    ///     meta.struct_field("ns:struct_example/", &path, "ns:field_example/", "URI")
    ///         .is_some()
    /// );
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// ## Return value
    ///
    /// If successful, the returned string is in the form
    /// `schema_ns:struct_name[field_ns:field_name='field_value'].
    pub fn compose_field_selector(
        schema_ns: &str,
        struct_name: &str,
        field_ns: &str,
        field_name: &str,
        field_value: Option<&str>,
    ) -> XmpResult<String> {
        let c_schema_ns = CString::new(schema_ns).unwrap_or_default();
        let c_struct_name = CString::new(struct_name).unwrap_or_default();
        let c_field_ns = CString::new(field_ns).unwrap_or_default();
        let c_field_name = CString::new(field_name).unwrap_or_default();
        let c_field_value = CString::new(field_value.unwrap_or_default()).unwrap_or_default();

        let mut err = ffi::CXmpError::default();

        unsafe {
            let result = CXmpString::from_ptr(ffi::CXmpMetaComposeFieldSelector(
                &mut err,
                c_schema_ns.as_ptr(),
                c_struct_name.as_ptr(),
                c_field_ns.as_ptr(),
                c_field_name.as_ptr(),
                if c_field_value == CString::default() {
                    std::ptr::null()
                } else {
                    c_field_value.as_ptr()
                },
            ));

            XmpError::raise_from_c(&err)?;
            Ok(result.as_string())
        }
    }

    /// Composes the path expression for a qualifier.
    ///
    /// ## Arguments
    ///
    /// * `schema_ns` and `prop_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `qual_ns` and `qual_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Return value
    ///
    /// If successful, the returned string is in the form
    /// `schema_ns:prop_name/?qual_ns:qual_name`.
    pub fn compose_qualifier_path(
        schema_ns: &str,
        prop_path: &str,
        qual_ns: &str,
        qual_name: &str,
    ) -> XmpResult<String> {
        let c_schema_ns = CString::new(schema_ns).unwrap_or_default();
        let c_prop_name = CString::new(prop_path).unwrap_or_default();
        let c_qual_ns = CString::new(qual_ns).unwrap_or_default();
        let c_qual_name = CString::new(qual_name).unwrap_or_default();

        let mut err = ffi::CXmpError::default();

        unsafe {
            let result = CXmpString::from_ptr(ffi::CXmpMetaComposeQualifierPath(
                &mut err,
                c_schema_ns.as_ptr(),
                c_prop_name.as_ptr(),
                c_qual_ns.as_ptr(),
                c_qual_name.as_ptr(),
            ));

            XmpError::raise_from_c(&err)?;
            Ok(result.as_string())
        }
    }

    /// Composes the path expression for a field in a struct.
    ///
    /// ## Arguments
    ///
    /// * `struct_ns` and `struct_path`: See [Accessing
    ///   properties](#accessing-properties).
    /// * `field_ns` and `field_name` take the same form (i.e. see [Accessing
    ///   properties](#accessing-properties) again.)
    ///
    /// ## Return value
    ///
    /// If successful, the returned string is in the form
    /// `struct_ns:struct_name/field_ns:field_name`.
    pub fn compose_struct_field_path(
        struct_ns: &str,
        struct_path: &str,
        field_ns: &str,
        field_name: &str,
    ) -> XmpResult<String> {
        let c_struct_ns = CString::new(struct_ns).unwrap_or_default();
        let c_struct_name = CString::new(struct_path).unwrap_or_default();
        let c_field_ns = CString::new(field_ns).unwrap_or_default();
        let c_field_name = CString::new(field_name).unwrap_or_default();

        let mut err = ffi::CXmpError::default();

        unsafe {
            let result = CXmpString::from_ptr(ffi::CXmpMetaComposeStructFieldPath(
                &mut err,
                c_struct_ns.as_ptr(),
                c_struct_name.as_ptr(),
                c_field_ns.as_ptr(),
                c_field_name.as_ptr(),
            ));

            XmpError::raise_from_c(&err)?;
            Ok(result.as_string())
        }
    }

    /// Sorts the data model tree of an XMP object.
    ///
    /// Use this function to sort the data model of an XMP object into a
    /// canonical order. This can be convenient when comparing data models,
    /// (e.g. by text comparison of `{:#?}` output).
    ///
    /// At the top level the namespaces are sorted by their prefixes. Within a
    /// namespace, the top level properties are sorted by name. Within a struct,
    /// the fields are sorted by their qualified name, i.e. their XML
    /// `prefix:local` form. Unordered arrays of simple items are sorted by
    /// value. Language Alternative arrays are sorted by the `xml:lang`
    /// qualifiers, with the `x-default` item placed first.
    ///
    /// If this function is not called, the data model will typically appear
    /// in order of construction. In other words, content parsed from a file
    /// or string will appear in the order that it did in the source material.
    /// Properties added subsequently will generally be appended in the order of
    /// addition within each container.
    pub fn sort(&mut self) -> XmpResult<()> {
        if let Some(m) = self.m {
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSort(m, &mut err);
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Returns the client-assigned name of this XMP object.
    ///
    /// This name is the empty string by default.
    ///
    /// See also [`XmpMeta::set_name`].
    pub fn name(&self) -> String {
        if let Some(m) = self.m {
            let mut err = ffi::CXmpError::default();
            unsafe { CXmpString::from_ptr(ffi::CXmpMetaGetObjectName(m, &mut err)).as_string() }
        } else {
            String::default()
        }
    }

    /// Assigns a name to this XMP object.
    ///
    /// This name can be retrieved via [`XmpMeta::name`].
    ///
    /// This name is for client use only and it not interpreted by
    /// the XMP Toolkit.
    pub fn set_name(&mut self, name: &str) -> XmpResult<()> {
        if let Some(m) = self.m {
            let c_name = CString::new(name.as_bytes())?;
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpMetaSetObjectName(m, &mut err, c_name.as_ptr());
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(no_cpp_toolkit())
        }
    }

    /// Creates a new `XmpMeta` struct and populates it with metadata from a
    /// string containing serialized RDF. This string must be a complete RDF
    /// parse stream.
    pub fn from_str_with_options(s: &str, options: FromStrOptions) -> XmpResult<Self> {
        let mut err = ffi::CXmpError::default();
        let bytes = s.as_bytes();

        let m = unsafe {
            ffi::CXmpMetaParseFromBuffer(
                &mut err,
                bytes.as_ptr(),
                bytes.len() as u32,
                options.options,
            )
        };

        XmpError::raise_from_c(&err)?;

        let result = XmpMeta { m: Some(m) };

        if options.options & 0x01 != 0 {
            // Caller has asked that we require an `<x:xmpmeta>` element
            // when parsing this XMP payload. If no such element is found,
            // the C++ XMP Toolkit will "succeed" and return an `SXMPMeta`
            // object with no content. In Rust, we translate that to
            // an error condition signaling that the `<x:xmpmeta>` element
            // was missing.

            let mut prop_iter = result.iter(IterOptions::default());
            if prop_iter.next().is_none() {
                return Err(XmpError {
                    error_type: XmpErrorType::XmpMetaElementMissing,
                    debug_message: "x:xmpmeta element not found".to_owned(),
                });
            }
        }

        Ok(result)
    }

    /// Converts metadata in this XMP object into a string as RDF.
    ///
    /// In many cases, this struct's implementation of [`Display`]
    /// will provide reasonable default behavior. (In other words,
    /// you can often call `xmp.to_string()` or include an `XmpMeta`
    /// object directly in a format string).
    ///
    /// Use this function, together with [`ToStringOptions`] if you
    /// need more control over output formats.
    ///
    /// [`Display`]: std::fmt::Display
    pub fn to_string_with_options(&self, options: ToStringOptions) -> XmpResult<String> {
        if let Some(m) = self.m {
            let c_newline = CString::new(options.newline).unwrap_or_default();
            let c_indent = CString::new(options.indent).unwrap_or_default();

            let mut err = ffi::CXmpError::default();

            unsafe {
                let result = CXmpString::from_ptr(ffi::CXmpMetaSerializeToBuffer(
                    m,
                    &mut err,
                    options.options,
                    options.padding,
                    c_newline.as_ptr(),
                    c_indent.as_ptr(),
                    options.base_indent,
                ));

                XmpError::raise_from_c(&err)?;

                Ok(result.as_string())
            }
        } else {
            Err(no_cpp_toolkit())
        }
    }
}

impl<'a> XmpMeta {
    /// Returns an iterator over the schema and properties within an XMP object.
    ///
    /// The top of the XMP data tree is a single root node. This does not
    /// appear explicitly in an iteration.
    ///
    /// Beneath the root are schema nodes; these collect the top-level
    /// properties in the same namespace. They are created and destroyed
    /// implicitly.
    ///
    /// Beneath the schema nodes are the property nodes. The nodes below a
    /// property node depend on its type (simple, struct, or array) and whether
    /// it has qualifiers.
    ///
    /// The [`IterOptions`] struct defines a starting point for the iteration,
    /// and options that control how it proceeds. By default, iteration starts
    /// at the root and visits all nodes beneath it in a depth-first manner. The
    /// root node iteself is not visited; the first visited node is a schema
    /// node. You can provide a schema name or property path to select a
    /// different starting node. By default, this visits the named root node
    /// first then all nodes beneath it in a depth-first manner.
    pub fn iter(&'a self, options: IterOptions) -> XmpIterator<'a> {
        XmpIterator::new(self, options)
    }
}

impl Clone for XmpMeta {
    /// Returns a deep copy of the XMP metadata packet.
    ///
    /// In the unlikely event of a C++ error reported from the
    /// underlying C++ XMP Toolkit operation, this function will
    /// fail silently and generate an empty XMP data model.
    fn clone(&self) -> Self {
        if let Some(m) = self.m {
            let mut err = ffi::CXmpError::default();
            let m = unsafe { ffi::CXmpMetaClone(m, &mut err) };
            if m.is_null() {
                Self { m: None }
            } else {
                Self { m: Some(m) }
            }
        } else {
            Self { m: None }
        }
    }
}

impl fmt::Debug for XmpMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        if let Some(m) = self.m {
            let mut result = String::default();

            // SAFETY: `m` is a valid `CXmpMeta` owned by `self`. `result`
            // outlives this call and is not otherwise accessed until it
            // returns. C++ XMP Toolkit only invokes the callback during this
            // call, and always with a buffer that is valid for the length it
            // passes.
            unsafe {
                ffi::CXmpMetaDumpObj(
                    m,
                    (&raw mut result).cast::<c_void>(),
                    ffi::xmp_dump_to_string,
                );
            }

            if result.starts_with("Dumping ") {
                result.replace_range(0..8, "");
            }

            write!(f, "{}", result)
        } else {
            write!(f, "(C++ XMP Toolkit unavailable)")
        }
    }
}

impl fmt::Display for XmpMeta {
    /// Convert the XMP data model to RDF using a compact formatting.
    ///
    /// If the `:#` flag is used (alternate formatting), use
    /// Rust-style struct formatting.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        if f.alternate() {
            if self.m.is_none() {
                return write!(f, "ERROR (NoCppToolkit): C++ XMP Toolkit not available");
            }

            let mut ds = f.debug_struct("XmpMeta");
            ds.field("@name", &self.name());

            for schema in self.iter(IterOptions::default().immediate_children_only()) {
                let prefix = XmpMeta::namespace_prefix(&schema.schema_ns)
                    .unwrap_or("-no prefix-".to_owned());
                ds.field(
                    prefix.trim_end_matches(':'),
                    &PropertyDisplayHelper(self, &schema),
                );
            }

            ds.finish()
        } else {
            match self.to_string_with_options(
                ToStringOptions::default()
                    .omit_packet_wrapper()
                    .omit_all_formatting(),
            ) {
                Ok(s) => write!(f, "{}", s.trim_end()),
                Err(err) => write!(f, "ERROR ({:#?}): {}", err.error_type, err.debug_message),
            }
        }
    }
}

struct PropertyDisplayHelper<'a>(pub &'a XmpMeta, pub &'a XmpProperty);

impl fmt::Debug for PropertyDisplayHelper<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        let mut flags: Vec<&'static str> = vec![];
        let value = &self.1.value;

        if value.is_schema_node() {
            flags.push("schema");
        }
        if value.is_uri() {
            flags.push("uri");
        }
        if value.is_struct() {
            flags.push("struct");
        }
        if value.is_array() {
            flags.push("array");
        }
        if value.is_ordered() {
            flags.push("ordered");
        }
        if value.is_alt_text() {
            flags.push("alt_text");
        } else if value.is_alternate() {
            flags.push("alternate");
        }
        if value.has_qualifiers() {
            flags.push("qualified");
        }
        if value.is_qualifier() {
            flags.push("qualifier");
        }

        let node_type = flags.join(" ");

        let mut ds = f.debug_struct(&node_type);
        if value.is_schema_node() {
            ds.field("@ns", &self.1.schema_ns);
        }

        if !value.value.is_empty() {
            ds.field("@value", &value.value);
        }

        let ns_prefix = XmpMeta::namespace_prefix(&self.1.schema_ns)
            .unwrap_or_else(|| "-no-prefix-".to_owned());

        let path_prefix = if !value.is_schema_node() {
            Some(format!("{name}/", name = self.1.name))
        } else {
            None
        };

        if value.is_array() {
            ds.field("@items", &PropertyListHelper(self.0, self.1));
        } else {
            for prop in self.0.iter(
                IterOptions::default()
                    .property(&self.1.schema_ns, &self.1.name)
                    .immediate_children_only(),
            ) {
                let name = if let Some(ref path_prefix) = path_prefix {
                    prop.name.trim_start_matches(path_prefix).to_owned()
                } else {
                    prop.name.to_owned()
                };

                let name = name.trim_start_matches(&ns_prefix).to_owned();

                if prop.value.has_no_flags() && prop.schema_ns == self.1.schema_ns {
                    ds.field(&name, &prop.value.value);
                } else {
                    ds.field(&name, &PropertyDisplayHelper(self.0, &prop));
                }
            }
        }

        ds.finish()
    }
}

struct PropertyListHelper<'a>(pub &'a XmpMeta, pub &'a XmpProperty);

impl fmt::Debug for PropertyListHelper<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        let mut dl = f.debug_list();

        for prop in self.0.iter(
            IterOptions::default()
                .property(&self.1.schema_ns, &self.1.name)
                .immediate_children_only(),
        ) {
            if prop.value.has_no_flags() && prop.schema_ns == self.1.schema_ns {
                dl.entry(&prop.value.value);
            } else {
                dl.entry(&PropertyDisplayHelper(self.0, &prop));
            }
        }

        dl.finish()
    }
}

impl Default for XmpMeta {
    fn default() -> Self {
        let mut err = ffi::CXmpError::default();
        let m = unsafe { ffi::CXmpMetaNew(&mut err) };
        if m.is_null() {
            XmpMeta { m: None }
        } else {
            XmpMeta { m: Some(m) }
        }
    }
}

impl FromStr for XmpMeta {
    type Err = XmpError;

    /// Creates a new `XmpMeta` struct and populates it with metadata from a
    /// string containing serialized RDF. This string must be a complete RDF
    /// parse stream.
    ///
    /// ## Arguments
    ///
    /// * `s`: XMP string to be read
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut err = ffi::CXmpError::default();
        let bytes = s.as_bytes();
        let m = unsafe {
            ffi::CXmpMetaParseFromBuffer(&mut err, bytes.as_ptr(), bytes.len() as u32, 0)
        };
        XmpError::raise_from_c(&err)?;

        Ok(XmpMeta { m: Some(m) })
    }
}

/// Per _XMP Toolkit SDK Programmer's Guide_, section _Multi-threading in the
/// API:_
///
/// > The functions in XMPCore and XMPFiles are thread safe. You must call
/// > the initialization and termination functions in a single-threaded manner;
/// > between those calls, you can use threads freely, following a multi-read,
/// > single-writer locking model. All locking is automatic and transparent.
unsafe impl Send for XmpMeta {}

/// An iterator that provides access to items within a property array.
///
/// Create via [`XmpMeta::property_array`].
pub struct ArrayProperty<'a> {
    meta: &'a XmpMeta,
    ns: CString,
    name: CString,
    index: i32,
}

impl Iterator for ArrayProperty<'_> {
    type Item = XmpValue<String>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(m) = self.meta.m {
            unsafe {
                let mut options: u32 = 0;
                let mut err = ffi::CXmpError::default();

                self.index += 1;

                CXmpString::from_ptr(ffi::CXmpMetaGetArrayItem(
                    m,
                    &mut err,
                    self.ns.as_ptr(),
                    self.name.as_ptr(),
                    self.index,
                    &mut options,
                ))
                .map(|value| XmpValue { value, options })
            }
        } else {
            None
        }
    }
}

/// Returns the pointer to pass to C++ as the string form of `value`.
///
/// C++ XMP Toolkit requires a null pointer when creating a struct or array
/// node, but treats a null pointer as an error when replacing the value of an
/// existing simple node. An empty string is therefore passed as null only when
/// `value` is flagged as a struct or array.
///
/// `c_value` must be the C string form of `value.value`. The returned pointer
/// is valid only for as long as `c_value` is.
fn value_ptr(value: &XmpValue<String>, c_value: &CStr) -> *const c_char {
    if value.value.is_empty() && value.options & xmp_prop::COMPOSITE_MASK != 0 {
        std::ptr::null()
    } else {
        c_value.as_ptr()
    }
}

pub(crate) fn no_cpp_toolkit() -> XmpError {
    XmpError {
        error_type: XmpErrorType::NoCppToolkit,
        debug_message: "C++ XMP Toolkit not available".to_owned(),
    }
}

/// Provides options for configuring the XMP parsing behavior
/// provided by [`XmpMeta::from_str_with_options`].
#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub struct FromStrOptions {
    pub(crate) options: u32,
}

impl FromStrOptions {
    pub(crate) const REQUIRE_XMP_META: u32 = 0x0001;
    // pub(crate) const PARSE_MORE_BUFFERS: u32 = 0x0002;
    pub(crate) const STRICT_ALIASING: u32 = 0x0004;

    /// Require a surrounding `x:xmpmeta` element.
    pub fn require_xmp_meta(mut self) -> Self {
        self.options |= Self::REQUIRE_XMP_META;
        self
    }

    /// Do not reconcile alias differences. If differences are found,
    /// return an `Err` result.
    pub fn strict_aliasing(mut self) -> Self {
        self.options |= Self::STRICT_ALIASING;
        self
    }
}

/// Provides options for configuring the XMP serialization behavior
/// provided by [`XmpMeta::to_string_with_options`].
///
/// Note that the Rust XMP Toolkit only provides UTF-8 string encodings.
/// No API is provided for accessing UTF-16 or UTF-32 string encodings.
///
/// We would welcome a PR that adds UTF-16 or UTF-32 encoding if you need
/// it, but we have no plans to implement this ourselves.
#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub struct ToStringOptions {
    pub(crate) padding: u32,
    pub(crate) newline: String,
    pub(crate) indent: String,
    pub(crate) base_indent: u32,
    pub(crate) options: u32,
}

impl ToStringOptions {
    pub(crate) const EXACT_PACKET_LENGTH: u32 = 0x0200;
    pub(crate) const INCLUDE_RDF_HASH: u32 = 0x2000;
    pub(crate) const INCLUDE_THUMBNAIL_PAD: u32 = 0x0100;
    pub(crate) const OMIT_ALL_FORMATTING: u32 = 0x0800;
    pub(crate) const OMIT_PACKET_WRAPPER: u32 = 0x0010;
    pub(crate) const OMIT_XMP_META_ELEMENT: u32 = 0x1000;
    pub(crate) const READ_ONLY_PACKET: u32 = 0x0020;
    pub(crate) const USE_CANONICAL_FORMAT: u32 = 0x0080;
    pub(crate) const USE_COMPACT_FORMAT: u32 = 0x0040;

    // NOTE: Not exposing API for non-UTF8 serializations for now.

    /// Set the amount of padding to be added if a writeable XML packet is
    /// created.
    ///
    /// If zero or this function is not called, an appropriate amount of padding
    /// is computed.
    pub fn set_padding(mut self, padding: u32) -> Self {
        self.padding = padding;
        self
    }

    /// Set the string to be used as a line terminator.
    ///
    /// If empty or this function is not called, defaults to
    /// linefeed, U+000A, the standard XML newline.
    pub fn set_newline(mut self, newline: String) -> Self {
        self.newline = newline;
        self
    }

    /// Set the string to be used for each level of indentation in the
    /// serialized RDF.
    ///
    /// If empty or this function is not called, defaults to two ASCII spaces,
    /// U+0020.
    pub fn set_indent_string(mut self, indent: String) -> Self {
        self.indent = indent;
        self
    }

    /// Set the number of levels of indentation to be used for the outermost XML
    /// element in the serialized RDF. This is convenient when embedding the
    /// RDF in other text.
    ///
    /// If this function is not called, the outermost XML element will have
    /// no indentation applied.
    pub fn set_base_indent(mut self, base_indent: u32) -> Self {
        self.base_indent = base_indent;
        self
    }

    /// Do not include an XML packet wrapper.
    ///
    /// This can not be specified together with
    /// [`ToStringOptions::read_only_packet`],
    /// [`ToStringOptions::include_thumbnail_pad`], or
    /// [`ToStringOptions::exact_packet_length`].
    pub fn omit_packet_wrapper(mut self) -> Self {
        self.options |= Self::OMIT_PACKET_WRAPPER;
        self
    }

    /// Create a read-only XML packet wapper.
    ///
    /// This can not be specified together with
    /// [`ToStringOptions::omit_packet_wrapper`].
    pub fn read_only_packet(mut self) -> Self {
        self.options |= Self::READ_ONLY_PACKET;
        self
    }

    /// Use a highly compact RDF syntax and layout.
    pub fn use_compact_format(mut self) -> Self {
        self.options |= Self::USE_COMPACT_FORMAT;
        self
    }

    /// Use a canonical form of RDF.
    pub fn use_canonical_format(mut self) -> Self {
        self.options |= Self::USE_CANONICAL_FORMAT;
        self
    }

    /// Include typical space for a JPEG thumbnail in the padding if
    /// no `xmp:Thumbnails` property is present.
    ///
    /// This can not be specified together with
    /// [`ToStringOptions::omit_packet_wrapper`].
    pub fn include_thumbnail_pad(mut self) -> Self {
        self.options |= Self::INCLUDE_THUMBNAIL_PAD;
        self
    }

    /// The padding parameter provides the overall packet length.
    /// The actual amount of padding is computed. An error is returned
    /// if the packet exceeds this length with no padding.
    ///
    /// This can not be specified together with
    /// [`ToStringOptions::omit_packet_wrapper`].
    pub fn exact_packet_length(mut self) -> Self {
        self.options |= Self::EXACT_PACKET_LENGTH;
        self
    }

    /// Omit all formatting whitespace.
    pub fn omit_all_formatting(mut self) -> Self {
        self.options |= Self::OMIT_ALL_FORMATTING;
        self
    }

    /// Omit the `x:xmpmeta` element surrounding the `rdf:RDF` element.
    pub fn omit_xmp_meta_element(mut self) -> Self {
        self.options |= Self::OMIT_XMP_META_ELEMENT;
        self
    }

    /// Include a rdf `Hash` and `Merged` flag in `x:xmpmeta` element.
    pub fn include_rdf_hash(mut self) -> Self {
        self.options |= Self::INCLUDE_RDF_HASH;
        self
    }
}

/// Describes how a new item should be placed relative to existing
/// items in an array.
///
/// **IMPORTANT:** Indices in XMP are 1-based, unlike Rust where
/// indices are typically 0-based.
///
/// Use with [`XmpMeta::set_array_item`].
pub enum ItemPlacement {
    /// Insert before the item at the specified index.
    InsertBeforeIndex(u32),

    /// Insert after the item at the specified index.
    InsertAfterIndex(u32),

    /// Replace the item currently at the specified index.
    ReplaceItemAtIndex(u32),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]
    #![allow(clippy::unwrap_used)]

    use crate::XmpMeta;

    const NS1: &str = "ns:test1/";
    const NS2: &str = "ns:test2/";

    #[test]
    fn new_empty() {
        let m = XmpMeta::new().unwrap();
        assert_eq!(format!("{:#?}", m), "XMPMeta object \"\"  (0x0)\n");
    }

    #[test]
    fn default() {
        let m = XmpMeta::default();
        assert_eq!(format!("{:#?}", m), "XMPMeta object \"\"  (0x0)\n");
    }

    mod from_file {
        use std::path::PathBuf;

        use crate::{tests::fixtures::*, XmpErrorType, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            assert_eq!(
                m.property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                    .unwrap(),
                XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                }
            );

            assert_eq!(
                m.property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                    .unwrap(),
                XmpValue {
                    value: "Dell 1905FP Color Profile".to_owned(),
                    options: 0
                }
            );

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn no_xmp() {
            let err = XmpMeta::from_file(fixture_path("no_xmp.txt")).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::Unavailable);
            assert_eq!(err.debug_message, "No XMP in file");
        }

        #[test]
        fn file_not_found() {
            let bad_path = PathBuf::from("doesnotexist.jpg");
            let err = XmpMeta::from_file(bad_path).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoFile);
        }
    }

    mod from_str {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            assert_eq!(
                m.property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                    .unwrap(),
                XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                }
            );

            assert_eq!(
                m.property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                    .unwrap(),
                XmpValue {
                    value: "Dell 1905FP Color Profile".to_owned(),
                    options: 0
                }
            );

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn bad_xmp() {
            // TXMPMeta::ParseFromBuffer doesn't seem to throw exceptions,
            // regardless of how badly-formed the XMP is. This test merely
            // confirms that we pass that behavior through.
            let m = XmpMeta::from_str("this is not XMP").unwrap();

            assert!(m
                .property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn entity_expansion_attack() {
            // Each entity expands to ten copies of the previous one, so this small
            // document would expand to 30 MB if expat didn't limit it.
            let mut entities = r#"<!ENTITY e0 "lol">"#.to_owned();

            for level in 1..=7 {
                let value = format!("&e{};", level - 1).repeat(10);
                entities.push_str(&format!(r#"<!ENTITY e{level} "{value}">"#));
            }

            let xmp = format!(
                r#"<!DOCTYPE xmp [{entities}]>
            <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
                <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/">
                    <xmp:Label>&e7;</xmp:Label>
                </rdf:Description>
            </rdf:RDF>"#
            );

            // As in `bad_xmp`, C++ XMP Toolkit may not report the parsing error.
            let label_len = XmpMeta::from_str(&xmp)
                .ok()
                .and_then(|m| m.property("http://ns.adobe.com/xap/1.0/", "Label"))
                .map_or(0, |label| label.value.len());

            assert!(label_len < 30_000_000, "entity expansion was not limited");
        }

        #[test]
        fn empty_string() {
            // TXMPMeta::ParseFromBuffer doesn't seem to throw exceptions,
            // regardless of how badly-formed the XMP is. This test merely
            // confirms that we pass that behavior through.
            let m = XmpMeta::from_str("").unwrap();

            assert!(m
                .property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }
    }

    mod from_str_with_options {
        use crate::{
            tests::fixtures::*, FromStrOptions, XmpError, XmpErrorType, XmpMeta, XmpValue,
        };

        const NO_META: &str = r#"<rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>
        <rdf:Description rdf:about=""
        xmlns:dc="http://purl.org/dc/elements/1.1/"
        xmlns:xap="http://ns.adobe.com/xap/1.0/"
        xmlns:xapMM="http://ns.adobe.com/xap/1.0/mm/"
        xmlns:tiff="http://ns.adobe.com/tiff/1.0/"
        xmlns:exif="http://ns.adobe.com/exif/1.0/"
        xmlns:photoshop="http://ns.adobe.com/photoshop/1.0/"
        xmlns:pdf="http://ns.adobe.com/pdf/1.3/"
        xmlns:pdfx="http://ns.adobe.com/pdfx/1.3/"
        xmlns:xapRights="http://ns.adobe.com/xap/1.0/rights/"
        dc:format="application/vnd.adobe.photoshop"
        xap:CreatorTool="Adobe Photoshop CS2 Windows"
        xap:CreateDate="2006-04-25T15:32:01+02:00"
        xap:ModifyDate="2006-04-27T15:38:36.655+02:00"
        xap:MetadataDate="2006-04-26T16:47:10+02:00"
        xapMM:DocumentID="uuid:FE607D9B5FD4DA118B7787757E22306B"
        xapMM:InstanceID="uuid:BF664E7B33D5DA119129F691B53239AD"
        tiff:Orientation="1"
        tiff:XResolution="720000/10000"
        tiff:YResolution="720000/10000"
        tiff:ResolutionUnit="2"
        tiff:NativeDigest="256,257,258,259,262,274,277,284,530,531,282,283,296,301,318,319,529,532,306,270,271,272,305,315,33432;6F0EC2A1D6ADFA4DF4BB00D7C83AFAC0"
        exif:PixelXDimension="200"
        exif:PixelYDimension="200"
        exif:ColorSpace="-1"
        exif:NativeDigest="36864,40960,40961,37121,37122,40962,40963,37510,40964,36867,36868,33434,33437,34850,34852,34855,34856,37377,37378,37379,37380,37381,37382,37383,37384,37385,37386,37396,41483,41484,41486,41487,41488,41492,41493,41495,41728,41729,41730,41985,41986,41987,41988,41989,41990,41991,41992,41993,41994,41995,41996,42016,0,2,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,22,23,24,25,26,27,28,30;D891A8B493E755131A3267739F6277DB"
        photoshop:ColorMode="3"
        photoshop:ICCProfile="Dell 1905FP Color Profile"
        photoshop:CaptionWriter="Stefan"
        photoshop:History=""
        pdf:Keywords="&quot;XMP  metadata  schema XML RDF&quot;"
        pdf:Copyright="2005 Adobe Systems Inc."
        pdfx:Copyright="2005 Adobe Systems Inc."
        xapRights:Marked="False">
        <dc:description>
        <rdf:Alt>
            <rdf:li xml:lang="x-default">a test file (öäüßÖÄÜ€中文)</rdf:li>
        </rdf:Alt>
        </dc:description>
        <dc:title>
        <rdf:Alt>
            <rdf:li xml:lang="x-default">Purple Square</rdf:li>
        </rdf:Alt>
        </dc:title>
        <dc:creator>
        <rdf:Seq>
            <rdf:li>Llywelyn</rdf:li>
        </rdf:Seq>
        </dc:creator>
        <dc:subject>
        <rdf:Bag>
            <rdf:li>purple</rdf:li>
            <rdf:li>square</rdf:li>
            <rdf:li>Stefan</rdf:li>
            <rdf:li>XMP</rdf:li>
            <rdf:li>XMPFiles</rdf:li>
            <rdf:li>test</rdf:li>
        </rdf:Bag>
        </dc:subject>
        </rdf:Description>
        </rdf:RDF>
        "#;

        #[test]
        fn default_options() {
            let m = XmpMeta::from_str_with_options(PURPLE_SQUARE_XMP, FromStrOptions::default())
                .unwrap();

            assert_eq!(
                m.property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                    .unwrap(),
                XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                }
            );

            assert_eq!(
                m.property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                    .unwrap(),
                XmpValue {
                    value: "Dell 1905FP Color Profile".to_owned(),
                    options: 0
                }
            );

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn missing_xmp_meta_required() {
            let err = XmpMeta::from_str_with_options(
                NO_META,
                FromStrOptions::default().require_xmp_meta(),
            )
            .unwrap_err();

            assert_eq!(
                err,
                XmpError {
                    error_type: XmpErrorType::XmpMetaElementMissing,
                    debug_message: "x:xmpmeta element not found".to_owned()
                }
            );
        }

        #[test]
        fn missing_xmp_meta_not_required() {
            let m = XmpMeta::from_str_with_options(NO_META, FromStrOptions::default()).unwrap();

            println!("m = {:#?}", m);

            assert_eq!(
                m.property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                    .unwrap(),
                XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                }
            );

            assert_eq!(
                m.property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                    .unwrap(),
                XmpValue {
                    value: "Dell 1905FP Color Profile".to_owned(),
                    options: 0
                }
            );

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn strict_aliasing_should_fail() {
            assert_eq!(
                XmpMeta::from_str_with_options(
                    INCONSISTENT_RDF,
                    FromStrOptions::default().strict_aliasing()
                )
                .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::BadXmp,
                    debug_message: "Mismatch between alias and base nodes".to_owned()
                }
            );
        }

        #[test]
        fn strict_aliasing_ignore() {
            assert_eq!(
                XmpMeta::from_str_with_options(INCONSISTENT_RDF, FromStrOptions::default())
                    .unwrap()
                    .to_string(),
                "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"Test:XMPCoreCoverage/kInconsistentRDF\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"> <dc:creator> <rdf:Seq> <rdf:li>DC Creator [1]</rdf:li> </rdf:Seq> </dc:creator> </rdf:Description> </rdf:RDF> </x:xmpmeta>"
            );
        }

        #[test]
        fn bad_xmp() {
            // TXMPMeta::ParseFromBuffer doesn't seem to throw exceptions,
            // regardless of how badly-formed the XMP is. This test merely
            // confirms that we pass that behavior through.
            let m = XmpMeta::from_str_with_options("this is not XMP", FromStrOptions::default())
                .unwrap();

            assert!(m
                .property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }

        #[test]
        fn empty_string() {
            // TXMPMeta::ParseFromBuffer doesn't seem to throw exceptions,
            // regardless of how badly-formed the XMP is. This test merely
            // confirms that we pass that behavior through.
            let m = XmpMeta::from_str_with_options("", FromStrOptions::default()).unwrap();

            assert!(m
                .property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                .is_none());

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }
    }

    mod to_string_with_options {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, ToStringOptions, XmpError, XmpErrorType, XmpMeta};

        #[test]
        fn simple_case() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn purple_square_default_options() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n            xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"\n            xmlns:xmpMM=\"http://ns.adobe.com/xap/1.0/mm/\"\n            xmlns:tiff=\"http://ns.adobe.com/tiff/1.0/\"\n            xmlns:exif=\"http://ns.adobe.com/exif/1.0/\"\n            xmlns:photoshop=\"http://ns.adobe.com/photoshop/1.0/\"\n            xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\"\n            xmlns:pdfx=\"http://ns.adobe.com/pdfx/1.3/\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\">\n         <dc:format>application/vnd.adobe.photoshop</dc:format>\n         <dc:description>\n            <rdf:Alt>\n               <rdf:li xml:lang=\"x-default\">a test file (öäüßÖÄÜ€中文)</rdf:li>\n            </rdf:Alt>\n         </dc:description>\n         <dc:title>\n            <rdf:Alt>\n               <rdf:li xml:lang=\"x-default\">Purple Square</rdf:li>\n            </rdf:Alt>\n         </dc:title>\n         <dc:creator>\n            <rdf:Seq>\n               <rdf:li>Llywelyn</rdf:li>\n            </rdf:Seq>\n         </dc:creator>\n         <dc:subject>\n            <rdf:Bag>\n               <rdf:li>purple</rdf:li>\n               <rdf:li>square</rdf:li>\n               <rdf:li>Stefan</rdf:li>\n               <rdf:li>XMP</rdf:li>\n               <rdf:li>XMPFiles</rdf:li>\n               <rdf:li>test</rdf:li>\n            </rdf:Bag>\n         </dc:subject>\n         <xmp:CreatorTool>Adobe Photoshop CS2 Windows</xmp:CreatorTool>\n         <xmp:CreateDate>2006-04-25T15:32:01+02:00</xmp:CreateDate>\n         <xmp:ModifyDate>2006-04-27T15:38:36.655+02:00</xmp:ModifyDate>\n         <xmp:MetadataDate>2006-04-26T16:47:10+02:00</xmp:MetadataDate>\n         <xmpMM:DocumentID>uuid:FE607D9B5FD4DA118B7787757E22306B</xmpMM:DocumentID>\n         <xmpMM:InstanceID>uuid:BF664E7B33D5DA119129F691B53239AD</xmpMM:InstanceID>\n         <tiff:Orientation>1</tiff:Orientation>\n         <tiff:XResolution>720000/10000</tiff:XResolution>\n         <tiff:YResolution>720000/10000</tiff:YResolution>\n         <tiff:ResolutionUnit>2</tiff:ResolutionUnit>\n         <tiff:NativeDigest>256,257,258,259,262,274,277,284,530,531,282,283,296,301,318,319,529,532,306,270,271,272,305,315,33432;6F0EC2A1D6ADFA4DF4BB00D7C83AFAC0</tiff:NativeDigest>\n         <exif:PixelXDimension>200</exif:PixelXDimension>\n         <exif:PixelYDimension>200</exif:PixelYDimension>\n         <exif:ColorSpace>-1</exif:ColorSpace>\n         <exif:NativeDigest>36864,40960,40961,37121,37122,40962,40963,37510,40964,36867,36868,33434,33437,34850,34852,34855,34856,37377,37378,37379,37380,37381,37382,37383,37384,37385,37386,37396,41483,41484,41486,41487,41488,41492,41493,41495,41728,41729,41730,41985,41986,41987,41988,41989,41990,41991,41992,41993,41994,41995,41996,42016,0,2,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,22,23,24,25,26,27,28,30;D891A8B493E755131A3267739F6277DB</exif:NativeDigest>\n         <photoshop:ColorMode>3</photoshop:ColorMode>\n         <photoshop:ICCProfile>Dell 1905FP Color Profile</photoshop:ICCProfile>\n         <photoshop:CaptionWriter>Stefan</photoshop:CaptionWriter>\n         <photoshop:History/>\n         <pdf:Keywords>\"XMP  metadata  schema XML RDF\"</pdf:Keywords>\n         <pdf:Copyright>2005 Adobe Systems Inc.</pdf:Copyright>\n         <pdfx:Copyright>2005 Adobe Systems Inc.</pdfx:Copyright>\n         <xmpRights:Marked>False</xmpRights:Marked>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                m.to_string_with_options(ToStringOptions::default())
                    .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                }
            );
        }

        #[test]
        fn set_padding() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().set_padding(700))
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                             \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn set_newline() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().set_newline("\r\n".to_owned()))
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\r\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\r\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\r\n      <rdf:Description rdf:about=\"\"\r\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\r\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\r\n         <xmpRights:Marked>True</xmpRights:Marked>\r\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\r\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\r\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\r\n         </Iptc4xmpCore:CreatorContactInfo>\r\n      </rdf:Description>\r\n   </rdf:RDF>\r\n</x:xmpmeta>\r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n                                                                                                    \r\n      \r\n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn set_indent_string() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().set_indent_string("    ".to_owned()))
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n    <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n        <rdf:Description rdf:about=\"\"\n                xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n                xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n            <xmpRights:Marked>True</xmpRights:Marked>\n            <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n                <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n                <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n            </Iptc4xmpCore:CreatorContactInfo>\n        </rdf:Description>\n    </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn set_base_indent() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().set_base_indent(2))
                    .unwrap(),
                "      <?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n      <x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n            <rdf:Description rdf:about=\"\"\n                  xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n                  xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n               <xmpRights:Marked>True</xmpRights:Marked>\n               <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n                  <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n                  <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n               </Iptc4xmpCore:CreatorContactInfo>\n            </rdf:Description>\n         </rdf:RDF>\n      </x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n      <?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn omit_packet_wrapper() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().omit_packet_wrapper())
                    .unwrap(),
                "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n"
            );
        }

        #[test]
        fn read_only_packet() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().read_only_packet())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"r\"?>"
            );
        }

        #[test]
        fn use_compact_format() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().use_compact_format())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n  <rdf:Description rdf:about=\"\"\n    xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n    xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\"\n   xmpRights:Marked=\"True\">\n   <Iptc4xmpCore:CreatorContactInfo\n    Iptc4xmpCore:CiAdrPcode=\"98110\"\n    Iptc4xmpCore:CiAdrCtry=\"US\"/>\n  </rdf:Description>\n </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn use_canonical_format() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().use_canonical_format())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo>\n            <rdf:Description>\n               <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n               <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n            </rdf:Description>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn include_thumbnail_pad() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().include_thumbnail_pad())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                            \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn exact_packet_length() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().set_padding(844).exact_packet_length())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n          \n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn exact_packet_length_error_cant_fit() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().exact_packet_length())
                    .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::BadSerialize,
                    debug_message: "Can't fit into specified packet size".to_owned()
                }
            );
        }

        #[test]
        fn omit_all_formatting() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().omit_all_formatting())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?> <x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\" xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\"> <xmpRights:Marked>True</xmpRights:Marked> <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\"> <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode> <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry> </Iptc4xmpCore:CreatorContactInfo> </rdf:Description> </rdf:RDF> </x:xmpmeta>                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 <?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn omit_xmp_meta_element() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().omit_xmp_meta_element())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n<?xpacket end=\"w\"?>"
            );
        }

        #[test]
        fn include_rdf_hash() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.to_string_with_options(ToStringOptions::default().include_rdf_hash())
                    .unwrap(),
                "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\" rdfhash=\"9F10048FD5304D02135F3E25F73BCE5A\" merged=\"0\">\n   <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n      <rdf:Description rdf:about=\"\"\n            xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"\n            xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\">\n         <xmpRights:Marked>True</xmpRights:Marked>\n         <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\">\n            <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode>\n            <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry>\n         </Iptc4xmpCore:CreatorContactInfo>\n      </rdf:Description>\n   </rdf:RDF>\n</x:xmpmeta>\n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                                                                                                    \n                           \n<?xpacket end=\"w\"?>"
            );
        }
    }

    mod register_namespace {
        use crate::{XmpErrorType, XmpMeta};

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap(),
                "dcterms:"
            );
        }

        #[test]
        fn empty_namespace() {
            let err = XmpMeta::register_namespace("", "dcterms").unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty namespace URI");
        }
    }

    mod namespace_prefix {
        use crate::{xmp_ns, XmpMeta};

        #[test]
        fn exists() {
            assert_eq!(
                XmpMeta::namespace_prefix(xmp_ns::XMP),
                Some("xmp:".to_owned())
            );
        }

        #[test]
        fn doesnt_exist() {
            assert_eq!(
                XmpMeta::namespace_prefix("zzz:http://ns.adobe.com/xap/1.0/"),
                None
            );
        }
    }

    mod namespace_uri {
        use crate::{xmp_ns, XmpMeta};

        #[test]
        fn exists() {
            assert_eq!(XmpMeta::namespace_uri("xmp:"), Some(xmp_ns::XMP.to_owned()));
        }

        #[test]
        fn doesnt_exist() {
            assert_eq!(XmpMeta::namespace_uri("zzz:"), None);
        }
    }

    mod debug_dump_namespaces {
        use crate::XmpMeta;

        #[test]
        fn happy_path() {
            let ns = XmpMeta::debug_dump_namespaces();
            println!("NAMESPACES = {}\n\n\n", ns);
            assert!(ns.starts_with("\nDumping namespace prefix to URI map"));
        }
    }

    mod contains_property {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta};

        #[test]
        fn exists() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert!(m.contains_property(xmp_ns::XMP, "CreatorTool"));
        }

        #[test]
        fn doesnt_exist() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert!(!m.contains_property(xmp_ns::XMP, "RandomProperty"));
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert!(!m.contains_property(xmp_ns::XMP, "CreatorTool"));
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert!(!m.contains_property("", "CreatorTool"));
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert!(!m.contains_property(xmp_ns::XMP, ""));
        }
    }

    mod contains_struct_field {
        use std::str::FromStr;

        use crate::{tests::fixtures::STRUCT_EXAMPLE, xmp_ns, XmpMeta};

        #[test]
        fn exists() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode"
            ));
        }

        #[test]
        fn doesnt_exist() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(!m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcodx"
            ));
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert!(!m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode"
            ));
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(!m.contains_struct_field(
                "",
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode"
            ));
        }

        #[test]
        fn empty_struct_name() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(!m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode"
            ));
        }

        #[test]
        fn empty_field_namespace() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(!m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                "",
                "CiAdrPcode"
            ));
        }

        #[test]
        fn empty_field_name() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(!m.contains_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                ""
            ));
        }
    }

    mod contains_qualifier {
        use std::str::FromStr;

        use crate::{tests::fixtures::QUAL_EXAMPLE, XmpMeta};

        #[test]
        fn exists() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m.contains_qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual"));
        }

        #[test]
        fn doesnt_exist() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(!m.contains_qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qualx"));
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert!(!m.contains_qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual"));
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(!m.contains_qualifier("", "QualProp1", "ns:test2/", "Qual"));
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(!m.contains_qualifier("ns:test1/", "", "ns:test2/", "Qual"));
        }

        #[test]
        fn empty_qual_namespace() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(!m.contains_qualifier("ns:test1/", "QualProp1", "", "Qual"));
        }

        #[test]
        fn empty_field_name() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(!m.contains_qualifier("ns:test1/", "QualProp1", "ns:test2/", ""));
        }
    }

    mod property {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property(xmp_ns::XMP, "CreatorTool"),
                Some(XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property(xmp_ns::XMP, "\0"), None);
        }
    }

    mod property_array {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, XmpMeta, XmpValue};

        #[test]
        fn happy_path_creator_seq() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            let mut creators: Vec<XmpValue<String>> = m
                .property_array("http://purl.org/dc/elements/1.1/", "creator")
                .collect();

            assert_eq!(creators.len(), 1);

            let creator = creators.pop().unwrap();
            assert_eq!(creator.value, "Llywelyn");
            assert_eq!(creator.options, 0);
        }

        #[test]
        fn happy_path_creator_bag() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            let mut subjects: Vec<String> = m
                .property_array("http://purl.org/dc/elements/1.1/", "subject")
                .map(|v| v.value)
                .collect();

            subjects.sort();

            assert_eq!(
                subjects,
                vec!("Stefan", "XMP", "XMPFiles", "purple", "square", "test")
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();

            let mut creator_iter = m.property_array("http://purl.org/dc/elements/1.1/", "creator");

            assert!(creator_iter.next().is_none());
        }

        #[test]
        fn no_such_property() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            let first_creator = m
                .property_array("http://purl.org/dc/elements/1.1/", "creatorx")
                .next();

            assert!(first_creator.is_none());
        }
    }

    mod property_bool {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_bool(xmp_ns::XMP_RIGHTS, "Marked"),
                Some(XmpValue {
                    value: false,
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property_bool(xmp_ns::XMP_RIGHTS, "Marked"), None);
        }

        #[test]
        fn unrecognizable_as_bool() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_bool(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn value_1_is_true() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_bool(xmp_ns::TIFF, "Orientation"),
                Some(XmpValue {
                    value: true,
                    options: 0
                })
            );
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_bool("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_bool(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_bool("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_bool(xmp_ns::XMP, "\0"), None);
        }
    }

    mod property_i32 {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_i32(xmp_ns::EXIF, "PixelXDimension"),
                Some(XmpValue {
                    value: 200,
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property_i32(xmp_ns::EXIF, "PixelXDimension"), None);
        }

        #[test]
        fn unrecognizable_as_int() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn bool_value() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32(xmp_ns::XMP_RIGHTS, "Marked"), None);
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i32(xmp_ns::XMP, "\0"), None);
        }
    }

    mod property_i64 {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_i64(xmp_ns::EXIF, "PixelXDimension"),
                Some(XmpValue {
                    value: 200,
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property_i64(xmp_ns::EXIF, "PixelXDimension"), None);
        }

        #[test]
        fn unrecognizable_as_int() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn bool_value() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64(xmp_ns::XMP_RIGHTS, "Marked"), None);
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_i64(xmp_ns::XMP, "\0"), None);
        }
    }

    mod property_f64 {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_f64(xmp_ns::EXIF, "PixelXDimension"),
                Some(XmpValue {
                    value: 200.0,
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property_f64(xmp_ns::EXIF, "PixelXDimension"), None);
        }

        #[test]
        fn ratio() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64(xmp_ns::TIFF, "XResolution"), None);
        }

        #[test]
        fn unrecognizable_as_float() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn bool_value() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64(xmp_ns::XMP_RIGHTS, "Marked"), None);
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_f64(xmp_ns::XMP, "\0"), None);
        }
    }

    mod property_date {
        use crate::{
            tests::fixtures::*, xmp_ns, XmpDate, XmpDateTime, XmpMeta, XmpTime, XmpTimeZone,
            XmpValue,
        };

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(
                m.property_date(xmp_ns::XMP, "ModifyDate"),
                Some(XmpValue {
                    value: XmpDateTime {
                        date: Some(XmpDate {
                            year: 2006,
                            month: 4,
                            day: 27
                        }),
                        time: Some(XmpTime {
                            hour: 15,
                            minute: 38,
                            second: 36,
                            nanosecond: 655000000,
                            time_zone: Some(XmpTimeZone { hour: 2, minute: 0 }),
                        })
                    },
                    options: 0
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.property_date(xmp_ns::XMP, "ModifyDate"), None);
        }

        #[test]
        fn unrecognizable_as_date() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date(xmp_ns::XMP, "CreatorTool"), None);
        }

        #[test]
        fn bool_value() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date(xmp_ns::XMP_RIGHTS, "Marked"), None);
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date("", "CreatorTool"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date(xmp_ns::XMP, ""), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date("\0", "CreatorTool"), None);
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            assert_eq!(m.property_date(xmp_ns::XMP, "\0"), None);
        }
    }

    mod struct_field {
        use std::str::FromStr;

        use crate::{tests::fixtures::STRUCT_EXAMPLE, xmp_ns, XmpMeta, XmpValue};

        #[test]
        fn exists() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue {
                    value: "98110".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn doesnt_exist() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m
                .struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcodx"
                )
                .is_none());
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                ),
                None
            );
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m
                .struct_field("", "CreatorContactInfo", xmp_ns::IPTC_CORE, "CiAdrPcode")
                .is_none());
        }

        #[test]
        fn empty_struct_name() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m
                .struct_field(xmp_ns::IPTC_CORE, "", xmp_ns::IPTC_CORE, "CiAdrPcode")
                .is_none());
        }

        #[test]
        fn empty_field_namespace() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m
                .struct_field(xmp_ns::IPTC_CORE, "CreatorContactInfo", "", "CiAdrPcode")
                .is_none());
        }

        #[test]
        fn empty_field_name() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();
            assert!(m
                .struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    ""
                )
                .is_none());
        }
    }

    mod set_property {
        use crate::{
            tests::fixtures::*, xmp_value::xmp_prop, ItemPlacement, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn replace_with_empty_string() {
            let mut m = XmpMeta::default();

            XmpMeta::register_namespace("ns:test/", "test").unwrap();

            m.set_property("ns:test/", "Prop", &"value".into()).unwrap();
            m.set_property("ns:test/", "Prop", &"".into()).unwrap();

            assert_eq!(m.property("ns:test/", "Prop").unwrap(), XmpValue::from(""));
        }

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            assert_eq!(
                m.property("http://purl.org/dc/terms/", "provenance")
                    .unwrap(),
                XmpValue {
                    value: "blah".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            m.set_property(
                "http://purl.org/dc/terms/",
                "provenance",
                &XmpValue::<String>::from("blah").set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property("http://purl.org/dc/terms/", "provenance")
                    .unwrap(),
                XmpValue {
                    value: "blah".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let err = m
                .set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn empty_string_is_array() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property("ns:test2/", "Bag", &(XmpValue::from("").set_is_array(true)))
                .unwrap();

            m.set_array_item(
                "ns:test2/",
                "Bag",
                ItemPlacement::ReplaceItemAtIndex(1),
                &"BagItem 2".into(),
            )
            .unwrap();

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmlns:xmpMM=\"http://ns.adobe.com/xap/1.0/mm/\" xmlns:photoshop=\"http://ns.adobe.com/photoshop/1.0/\" xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\" xmlns:pdfx=\"http://ns.adobe.com/pdfx/1.3/\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\" xmlns:tiff=\"http://ns.adobe.com/tiff/1.0/\" xmlns:exif=\"http://ns.adobe.com/exif/1.0/\" xmlns:ns2=\"ns:test2/\"> <dc:format>application/vnd.adobe.photoshop</dc:format> <dc:description> <rdf:Alt> <rdf:li xml:lang=\"x-default\">a test file (öäüßÖÄÜ€中文)</rdf:li> </rdf:Alt> </dc:description> <dc:title> <rdf:Alt> <rdf:li xml:lang=\"x-default\">Purple Square</rdf:li> </rdf:Alt> </dc:title> <dc:creator> <rdf:Seq> <rdf:li>Llywelyn</rdf:li> </rdf:Seq> </dc:creator> <dc:subject> <rdf:Bag> <rdf:li>purple</rdf:li> <rdf:li>square</rdf:li> <rdf:li>Stefan</rdf:li> <rdf:li>XMP</rdf:li> <rdf:li>XMPFiles</rdf:li> <rdf:li>test</rdf:li> </rdf:Bag> </dc:subject> <xmp:CreatorTool>Adobe Photoshop CS2 Windows</xmp:CreatorTool> <xmp:CreateDate>2006-04-25T15:32:01+02:00</xmp:CreateDate> <xmp:ModifyDate>2006-04-27T15:38:36.655+02:00</xmp:ModifyDate> <xmp:MetadataDate>2006-04-26T16:47:10+02:00</xmp:MetadataDate> <xmpMM:DocumentID>uuid:FE607D9B5FD4DA118B7787757E22306B</xmpMM:DocumentID> <xmpMM:InstanceID>uuid:BF664E7B33D5DA119129F691B53239AD</xmpMM:InstanceID> <photoshop:ColorMode>3</photoshop:ColorMode> <photoshop:ICCProfile>Dell 1905FP Color Profile</photoshop:ICCProfile> <photoshop:CaptionWriter>Stefan</photoshop:CaptionWriter> <pdf:Keywords>\"XMP  metadata  schema XML RDF\"</pdf:Keywords> <pdf:Copyright>2005 Adobe Systems Inc.</pdf:Copyright> <pdfx:Copyright>2005 Adobe Systems Inc.</pdfx:Copyright> <xmpRights:Marked>False</xmpRights:Marked> <tiff:Orientation>1</tiff:Orientation> <tiff:XResolution>720000/10000</tiff:XResolution> <tiff:YResolution>720000/10000</tiff:YResolution> <tiff:ResolutionUnit>2</tiff:ResolutionUnit> <exif:ColorSpace>65535</exif:ColorSpace> <exif:PixelXDimension>200</exif:PixelXDimension> <exif:PixelYDimension>200</exif:PixelYDimension> <ns2:Bag> <rdf:Bag> <rdf:li>BagItem 2</rdf:li> </rdf:Bag> </ns2:Bag> </rdf:Description> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn empty_string_is_struct() {
            let mut m = XmpMeta::default();

            XmpMeta::register_namespace("ns:test/", "test").unwrap();

            m.set_property(
                "ns:test/",
                "MyStruct",
                &(XmpValue::from("").set_is_struct(true)),
            )
            .unwrap();

            m.set_property("ns:test/", "MyStruct/test:Field1", &"value1".into())
                .unwrap();

            let prop = m.property("ns:test/", "MyStruct").unwrap();
            assert!(prop.is_struct());
            assert!(prop.value.is_empty());

            let field = m.property("ns:test/", "MyStruct/test:Field1").unwrap();
            assert_eq!(field.value, "value1");
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let err = m
                .set_property("http://purl.org/dc/terms/", "", &"blah".into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadXPath);
            assert_eq!(err.debug_message, "Empty property name");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let err = m
                .set_property("http://purl.org/dc/terms/", "x\0x", &"blah".into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod set_property_bool {
        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_bool(xmp_ns::XMP_RIGHTS, "Marked", &true.into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::XMP_RIGHTS, "Marked").unwrap(),
                XmpValue {
                    value: "True".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_bool(
                xmp_ns::XMP_RIGHTS,
                "Marked",
                &XmpValue::from(true).set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::XMP_RIGHTS, "Marked").unwrap(),
                XmpValue {
                    value: "True".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_property_bool(xmp_ns::XMP_RIGHTS, "Marked", &true.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m.set_property_bool("", "Marked", &true.into()).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty schema namespace URI");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_bool("x\0x", "Marked", &true.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod set_property_i32 {
        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_i32(xmp_ns::EXIF, "PixelXDimension", &225.into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_i32(
                xmp_ns::EXIF,
                "PixelXDimension",
                &XmpValue::from(225).set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_property_i32(xmp_ns::EXIF, "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_i32("", "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty schema namespace URI");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_i32("x\0x", "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod set_property_i64 {
        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_i64(xmp_ns::EXIF, "PixelXDimension", &225.into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_i64(
                xmp_ns::EXIF,
                "PixelXDimension",
                &XmpValue::from(225).set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_property_i64(xmp_ns::EXIF, "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_i64("", "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty schema namespace URI");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_i64("x\0x", "PixelXDimension", &225.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod set_property_f64 {
        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_f64(xmp_ns::EXIF, "PixelXDimension", &225.7.into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225.700000".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            m.set_property_f64(
                xmp_ns::EXIF,
                "PixelXDimension",
                &XmpValue::from(225.7).set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::EXIF, "PixelXDimension").unwrap(),
                XmpValue {
                    value: "225.700000".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_property_f64(xmp_ns::EXIF, "PixelXDimension", &225.7.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_f64("", "PixelXDimension", &225.7.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty schema namespace URI");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            let err = m
                .set_property_f64("x\0x", "PixelXDimension", &225.7.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod set_property_date {
        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, XmpDate, XmpDateTime, XmpErrorType,
            XmpMeta, XmpTime, XmpTimeZone, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let updated_time = XmpDateTime {
                date: Some(XmpDate {
                    year: 2022,
                    month: 10,
                    day: 19,
                }),
                time: Some(XmpTime {
                    hour: 20,
                    minute: 48,
                    second: 4,
                    nanosecond: 42,
                    time_zone: Some(XmpTimeZone {
                        hour: -7,
                        minute: 0,
                    }),
                }),
            };

            m.set_property_date(xmp_ns::XMP, "MetadataDate", &updated_time.into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::XMP, "MetadataDate").unwrap(),
                XmpValue {
                    value: "2022-10-19T20:48:04.000000042-07:00".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn options() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let updated_time = XmpDateTime {
                date: Some(XmpDate {
                    year: 2022,
                    month: 10,
                    day: 19,
                }),
                time: Some(XmpTime {
                    hour: 20,
                    minute: 48,
                    second: 4,
                    nanosecond: 42,
                    time_zone: Some(XmpTimeZone {
                        hour: -7,
                        minute: 0,
                    }),
                }),
            };

            m.set_property_date(
                xmp_ns::XMP,
                "MetadataDate",
                &XmpValue::from(updated_time).set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::XMP, "MetadataDate").unwrap(),
                XmpValue {
                    value: "2022-10-19T20:48:04.000000042-07:00".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();
            let updated_time = XmpDateTime {
                date: Some(XmpDate {
                    year: 2022,
                    month: 10,
                    day: 19,
                }),
                time: Some(XmpTime {
                    hour: 20,
                    minute: 48,
                    second: 4,
                    nanosecond: 42,
                    time_zone: Some(XmpTimeZone {
                        hour: -7,
                        minute: 0,
                    }),
                }),
            };

            let err = m
                .set_property_date(xmp_ns::XMP, "MetadataDate", &updated_time.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let updated_time = XmpDateTime::current().unwrap();

            let err = m
                .set_property_date("", "MetadataDate", &updated_time.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadSchema);
            assert_eq!(err.debug_message, "Empty schema namespace URI");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let updated_time = XmpDateTime::current().unwrap();

            let err = m
                .set_property_date("x\0x", "MetadataDate", &updated_time.into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod delete_property {
        use crate::{tests::fixtures::*, XmpError, XmpErrorType, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            assert_eq!(
                m.property("http://purl.org/dc/terms/", "provenance")
                    .unwrap(),
                XmpValue {
                    value: "blah".to_owned(),
                    options: 0
                }
            );

            m.delete_property("http://purl.org/dc/terms/", "provenance")
                .unwrap();

            assert!(m
                .property("http://purl.org/dc/terms/", "provenance")
                .is_none());
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            assert_eq!(
                m.delete_property("http://purl.org/dc/terms/", "provenance")
                    .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                }
            );
        }

        #[test]
        fn error_empty_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            assert_eq!(
                m.delete_property("http://purl.org/dc/terms/", "")
                    .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty property name".to_owned()
                }
            );
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            assert_eq!(
                m.delete_property("http://purl.org/dc/terms/", "x\0x")
                    .unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::NulInRustString,
                    debug_message: "Unable to convert to C string because a NUL byte was found"
                        .to_owned()
                }
            );
        }
    }

    mod array_item {
        use std::str::FromStr;

        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, ItemPlacement, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            assert_eq!(
                m.array_item(xmp_ns::DC, "subject", 4),
                Some(XmpValue {
                    value: "XMP".to_owned(),
                    options: 0
                })
            );
        }

        #[test]
        fn last_item() {
            let m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            assert_eq!(
                m.array_item(xmp_ns::DC, "subject", XmpMeta::LAST_ITEM),
                Some(XmpValue {
                    value: "test".to_owned(),
                    options: 0
                })
            );
        }

        #[test]
        fn item_options() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::ReplaceItemAtIndex(3),
                &XmpValue::from("Eric").set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.array_item(xmp_ns::DC, "subject", 3),
                Some(XmpValue {
                    value: "Eric".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                })
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();

            assert_eq!(m.array_item(xmp_ns::DC, "subject", 3), None);
        }

        #[test]
        fn error_empty_array_name() {
            let m = XmpMeta::default();

            assert_eq!(m.array_item(xmp_ns::DC, "", 3), None);
        }

        #[test]
        fn error_nul_in_name() {
            let m = XmpMeta::default();

            assert_eq!(m.array_item(xmp_ns::DC, "x\0x", 3), None);
        }

        #[test]
        fn error_zero_index() {
            let m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            assert_eq!(m.array_item(xmp_ns::DC, "subject", 0), None);
        }
    }

    mod set_array_item {
        use std::str::FromStr;

        use crate::{
            tests::fixtures::*, xmp_ns, xmp_value::xmp_prop, ItemPlacement, XmpError, XmpErrorType,
            XmpMeta, XmpValue,
        };

        #[test]
        fn replace_with_empty_string() {
            let mut m = XmpMeta::default();

            m.append_array_item(
                xmp_ns::DC,
                &XmpValue::from("subject").set_is_array(true),
                &"purple".into(),
            )
            .unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::ReplaceItemAtIndex(1),
                &"".into(),
            )
            .unwrap();

            assert_eq!(
                m.array_item(xmp_ns::DC, "subject", 1).unwrap(),
                XmpValue::from("")
            );
        }

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::ReplaceItemAtIndex(3),
                &XmpValue::from("Eric"),
            )
            .unwrap();

            let subjects: Vec<String> = m
                .property_array(xmp_ns::DC, "subject")
                .map(|v| {
                    assert!(v.options == 0);
                    v.value
                })
                .collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(
                subjects,
                ["purple", "square", "Eric", "XMP", "XMPFiles", "test"]
            );
        }

        #[test]
        fn insert_after_index() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::InsertAfterIndex(3),
                &XmpValue::from("Eric"),
            )
            .unwrap();

            let subjects: Vec<String> = m
                .property_array(xmp_ns::DC, "subject")
                .map(|v| {
                    assert!(v.options == 0);
                    v.value
                })
                .collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(
                subjects,
                ["purple", "square", "Stefan", "Eric", "XMP", "XMPFiles", "test"]
            );
        }

        #[test]
        fn insert_before_index() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::InsertBeforeIndex(3),
                &XmpValue::from("Eric"),
            )
            .unwrap();

            let subjects: Vec<String> = m
                .property_array(xmp_ns::DC, "subject")
                .map(|v| {
                    assert!(v.options == 0);
                    v.value
                })
                .collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(
                subjects,
                ["purple", "square", "Eric", "Stefan", "XMP", "XMPFiles", "test"]
            );
        }

        #[test]
        fn item_options() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.set_array_item(
                xmp_ns::DC,
                "subject",
                ItemPlacement::ReplaceItemAtIndex(3),
                &XmpValue::from("Eric").set_is_uri(true),
            )
            .unwrap();

            let subjects: Vec<XmpValue<String>> = m.property_array(xmp_ns::DC, "subject").collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(
                subjects,
                [
                    XmpValue {
                        value: "purple".to_owned(),
                        options: 0
                    },
                    XmpValue {
                        value: "square".to_owned(),
                        options: 0
                    },
                    XmpValue {
                        value: "Eric".to_owned(),
                        options: xmp_prop::VALUE_IS_URI
                    },
                    XmpValue {
                        value: "XMP".to_owned(),
                        options: 0
                    },
                    XmpValue {
                        value: "XMPFiles".to_owned(),
                        options: 0
                    },
                    XmpValue {
                        value: "test".to_owned(),
                        options: 0
                    }
                ]
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_array_item(
                    xmp_ns::DC,
                    "subject",
                    ItemPlacement::ReplaceItemAtIndex(3),
                    &XmpValue::from("Eric"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn insert_struct_item() {
            let mut m = XmpMeta::default();

            XmpMeta::register_namespace("ns:test/", "test").unwrap();

            // Create an array with a simple item.
            m.set_property(
                "ns:test/",
                "MyArray",
                &(XmpValue::from("").set_is_array(true)),
            )
            .unwrap();

            m.set_array_item(
                "ns:test/",
                "MyArray",
                ItemPlacement::ReplaceItemAtIndex(1),
                &"simple value".into(),
            )
            .unwrap();

            // Insert a struct item after the first (empty value with struct flag).
            m.set_array_item(
                "ns:test/",
                "MyArray",
                ItemPlacement::InsertAfterIndex(1),
                &(XmpValue::from("").set_is_struct(true)),
            )
            .unwrap();

            // Set a field on the struct item.
            m.set_property("ns:test/", "MyArray[2]/test:Field1", &"value1".into())
                .unwrap();

            let item = m.property("ns:test/", "MyArray[2]").unwrap();
            assert!(item.is_struct());

            let field = m.property("ns:test/", "MyArray[2]/test:Field1").unwrap();
            assert_eq!(field.value, "value1");
        }

        #[test]
        fn error_empty_array_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.set_array_item(
                    xmp_ns::DC,
                    "",
                    ItemPlacement::ReplaceItemAtIndex(3),
                    &"Eric".into(),
                ),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty array name".to_owned()
                })
            );
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.set_array_item(
                    xmp_ns::DC,
                    "x\0x",
                    ItemPlacement::ReplaceItemAtIndex(3),
                    &XmpValue::from("Author 1"),
                ),
                Err(XmpError {
                    error_type: XmpErrorType::NulInRustString,
                    debug_message: "Unable to convert to C string because a NUL byte was found"
                        .to_owned()
                })
            );
        }

        #[test]
        fn error_zero_index() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            assert_eq!(
                m.set_array_item(
                    xmp_ns::DC,
                    "subject",
                    ItemPlacement::ReplaceItemAtIndex(0),
                    &XmpValue::from("Author 1"),
                ),
                Err(XmpError {
                    error_type: XmpErrorType::BadIndex,
                    debug_message: "Array index out of bounds".to_owned()
                })
            );
        }
    }

    mod append_array_item {
        use crate::{xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::default();

            m.append_array_item(
                xmp_ns::DC,
                &XmpValue::from("creator").set_is_ordered(true),
                &XmpValue::from("Author 1"),
            )
            .unwrap();

            m.append_array_item(
                xmp_ns::DC,
                &XmpValue::from("creator").set_is_ordered(true),
                &XmpValue::from("Author 2"),
            )
            .unwrap();

            assert_eq!(
                m.property(xmp_ns::DC, "creator").unwrap(),
                XmpValue {
                    value: "".to_owned(),
                    options: xmp_prop::VALUE_IS_ARRAY | xmp_prop::ARRAY_IS_ORDERED
                }
            );

            let creators: Vec<XmpValue<String>> = m.property_array(xmp_ns::DC, "creator").collect();
            println!("creators = {:#?}", creators);

            let mut creators_iter = creators.iter();

            let creator = creators_iter.next().unwrap();
            assert_eq!(creator.value, "Author 1");
            assert_eq!(creator.options, 0);

            let creator = creators_iter.next().unwrap();
            assert_eq!(creator.value, "Author 2");
            assert_eq!(creator.options, 0);

            assert_eq!(creators_iter.next(), None);
        }

        #[test]
        fn item_options() {
            let mut m = XmpMeta::default();

            m.append_array_item(
                xmp_ns::DC,
                &XmpValue::from("creator").set_is_ordered(true),
                &XmpValue::from("Author 1"),
            )
            .unwrap();

            m.append_array_item(
                xmp_ns::DC,
                &XmpValue::from("creator").set_is_ordered(true),
                &XmpValue::from("Author 2").set_is_uri(true),
            )
            .unwrap();

            let creators: Vec<XmpValue<String>> = m.property_array(xmp_ns::DC, "creator").collect();
            println!("creators = {:#?}", creators);

            let mut creators_iter = creators.iter();

            let creator = creators_iter.next().unwrap();
            assert_eq!(creator.value, "Author 1");
            assert_eq!(creator.options, 0);

            let creator = creators_iter.next().unwrap();
            assert_eq!(creator.value, "Author 2");
            assert_eq!(creator.options, xmp_prop::VALUE_IS_URI);

            assert_eq!(creators_iter.next(), None);
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .append_array_item(
                    xmp_ns::DC,
                    &XmpValue::from("creator").set_is_ordered(true),
                    &XmpValue::from("Author 1"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn append_struct_item_with_empty_value() {
            let mut m = XmpMeta::default();

            XmpMeta::register_namespace("ns:test/", "test").unwrap();

            // Create an array and append a struct item (empty value with struct flag).
            m.append_array_item(
                "ns:test/",
                &XmpValue::from("MyArray").set_is_ordered(true),
                &(XmpValue::from("").set_is_struct(true)),
            )
            .unwrap();

            // Set a field on the struct item we just appended.
            m.set_property("ns:test/", "MyArray[1]/test:Field1", &"value1".into())
                .unwrap();

            let item = m.property("ns:test/", "MyArray[1]").unwrap();
            assert!(item.is_struct());

            let field = m.property("ns:test/", "MyArray[1]/test:Field1").unwrap();
            assert_eq!(field.value, "value1");
        }

        #[test]
        fn error_empty_array_name() {
            let mut m = XmpMeta::default();

            let err = m
                .append_array_item(
                    xmp_ns::DC,
                    &XmpValue::from("").set_is_ordered(true),
                    &XmpValue::from("Author 1"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadXPath);
            assert_eq!(err.debug_message, "Empty array name");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            let err = m
                .append_array_item(
                    xmp_ns::DC,
                    &XmpValue::from("x\0x").set_is_ordered(true),
                    &XmpValue::from("Author 1"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod delete_array_item {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, xmp_ns, XmpError, XmpErrorType, XmpMeta};

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.delete_array_item(xmp_ns::DC, "subject", 3).unwrap();

            let subjects: Vec<String> = m
                .property_array(xmp_ns::DC, "subject")
                .map(|v| {
                    assert!(v.options == 0);
                    v.value
                })
                .collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(subjects, ["purple", "square", "XMP", "XMPFiles", "test"]);
        }

        #[test]
        fn last_item() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            m.delete_array_item(xmp_ns::DC, "subject", XmpMeta::LAST_ITEM)
                .unwrap();

            let subjects: Vec<String> = m
                .property_array(xmp_ns::DC, "subject")
                .map(|v| {
                    assert!(v.options == 0);
                    v.value
                })
                .collect();

            println!("subjects = {:#?}", subjects);

            assert_eq!(subjects, ["purple", "square", "Stefan", "XMP", "XMPFiles"]);
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            assert_eq!(
                m.delete_array_item(xmp_ns::DC, "subject", 3),
                Err(XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                })
            );
        }

        #[test]
        fn error_empty_array_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.delete_array_item(xmp_ns::DC, "", 3),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty array name".to_owned()
                })
            );
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.delete_array_item(xmp_ns::DC, "x\0x", 3),
                Err(XmpError {
                    error_type: XmpErrorType::NulInRustString,
                    debug_message: "Unable to convert to C string because a NUL byte was found"
                        .to_owned()
                })
            );
        }

        #[test]
        fn error_zero_index() {
            let mut m = XmpMeta::from_str(ARRAY_EXAMPLE).unwrap();

            assert_eq!(
                m.delete_array_item(xmp_ns::DC, "subject", 0),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Array index must be larger than zero".to_owned()
                })
            );
        }
    }

    mod array_len {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, XmpMeta};

        #[test]
        fn happy_path_creator_seq() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();
            assert_eq!(
                m.array_len("http://purl.org/dc/elements/1.1/", "creator"),
                1
            );
        }

        #[test]
        fn happy_path_creator_bag() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();
            assert_eq!(
                m.array_len("http://purl.org/dc/elements/1.1/", "subject"),
                6
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                m.array_len("http://purl.org/dc/elements/1.1/", "creator"),
                0
            );
        }

        #[test]
        fn no_such_property() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            assert_eq!(
                m.array_len("http://purl.org/dc/elements/1.1/", "creatorx"),
                0
            );
        }
    }

    mod set_struct_field {
        use std::str::FromStr;

        use crate::{
            tests::fixtures, xmp_ns, xmp_value::xmp_prop, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(fixtures::STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue {
                    value: "98110".to_owned(),
                    options: 0
                }
            );

            m.set_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode",
                &XmpValue::from("95110"),
            )
            .unwrap();

            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue {
                    value: "95110".to_owned(),
                    options: 0
                }
            );
        }

        #[test]
        fn item_options() {
            let mut m = XmpMeta::from_str(fixtures::STRUCT_EXAMPLE).unwrap();

            m.set_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode",
                &XmpValue::from("95110").set_is_uri(true),
            )
            .unwrap();

            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue {
                    value: "95110".to_owned(),
                    options: xmp_prop::VALUE_IS_URI
                }
            );
        }

        #[test]
        fn empty_struct_and_array() {
            XmpMeta::register_namespace("ns:test/", "test").unwrap();

            let mut m = XmpMeta::default();

            m.set_struct_field(
                "ns:test/",
                "Outer",
                "ns:test/",
                "Inner",
                &XmpValue::from("").set_is_struct(true),
            )
            .unwrap();

            // Setting only the most specific array flag should also work.
            m.set_struct_field(
                "ns:test/",
                "Outer",
                "ns:test/",
                "List",
                &XmpValue::from("").set_is_ordered(true),
            )
            .unwrap();

            let inner = m
                .struct_field("ns:test/", "Outer", "ns:test/", "Inner")
                .unwrap();

            assert!(inner.is_struct());

            let list = m
                .struct_field("ns:test/", "Outer", "ns:test/", "List")
                .unwrap();

            assert!(list.is_array());
            assert!(list.is_ordered());
        }

        #[test]
        fn replace_with_empty_string() {
            let mut m = XmpMeta::from_str(fixtures::STRUCT_EXAMPLE).unwrap();

            m.set_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode",
                &"".into(),
            )
            .unwrap();

            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue::from("")
            );
        }

        #[test]
        fn error_struct_with_string_value() {
            let mut m = XmpMeta::from_str(fixtures::STRUCT_EXAMPLE).unwrap();

            let err = m
                .set_struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                    &XmpValue::from("95110").set_is_struct(true),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadOptions);
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                    &XmpValue::from("95110"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_struct_name() {
            let mut m = XmpMeta::default();

            let err = m
                .set_struct_field(
                    xmp_ns::IPTC_CORE,
                    "",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                    &XmpValue::from("95110"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadXPath);
            assert_eq!(err.debug_message, "Empty struct name");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            let err = m
                .set_struct_field(
                    xmp_ns::IPTC_CORE,
                    "x\0x",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                    &XmpValue::from("95110"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod delete_struct_field {
        use std::str::FromStr;

        use crate::{tests::fixtures, xmp_ns, XmpErrorType, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(fixtures::STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                m.struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .unwrap(),
                XmpValue {
                    value: "98110".to_owned(),
                    options: 0
                }
            );

            m.delete_struct_field(
                xmp_ns::IPTC_CORE,
                "CreatorContactInfo",
                xmp_ns::IPTC_CORE,
                "CiAdrPcode",
            )
            .unwrap();

            assert!(m
                .struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode"
                )
                .is_none());
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .delete_struct_field(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_struct_name() {
            let mut m = XmpMeta::default();

            let err = m
                .delete_struct_field(xmp_ns::IPTC_CORE, "", xmp_ns::IPTC_CORE, "CiAdrPcode")
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadXPath);
            assert_eq!(err.debug_message, "Empty struct name");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            let err = m
                .delete_struct_field(xmp_ns::IPTC_CORE, "x\0x", xmp_ns::IPTC_CORE, "CiAdrPcode")
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod qualifier {
        use std::str::FromStr;

        use crate::{tests::fixtures::QUAL_EXAMPLE, xmp_value::xmp_prop, XmpMeta, XmpValue};

        #[test]
        fn exists() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();

            assert_eq!(
                m.qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual")
                    .unwrap(),
                XmpValue {
                    value: "Qual value".to_owned(),
                    options: xmp_prop::IS_QUALIFIER
                }
            );
        }

        #[test]
        fn doesnt_exist() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m
                .qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qualx")
                .is_none());
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                m.qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual"),
                None
            );
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m.qualifier("", "QualProp1", "ns:test2/", "Qual").is_none());
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m.qualifier("ns:test1/", "", "ns:test2/", "Qual").is_none());
        }

        #[test]
        fn empty_qual_namespace() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m.qualifier("ns:test1/", "QualProp1", "", "Qual").is_none());
        }

        #[test]
        fn empty_field_name() {
            let m = XmpMeta::from_str(QUAL_EXAMPLE).unwrap();
            assert!(m
                .qualifier("ns:test1/", "QualProp1", "ns:test2/", "")
                .is_none());
        }
    }

    mod set_qualifier {
        use super::{NS1, NS2};
        use crate::{xmp_ns, XmpErrorType, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            XmpMeta::register_namespace(NS1, "ns1").unwrap();
            XmpMeta::register_namespace(NS2, "ns2").unwrap();

            let mut m = XmpMeta::default();

            m.set_property(NS1, "QualProp1", &"Prop value".into())
                .unwrap();
            m.set_qualifier(NS1, "QualProp1", NS2, "Qual1", &"Qual1 value".into())
                .unwrap();

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:ns1=\"ns:test1/\" xmlns:ns2=\"ns:test2/\"> <ns1:QualProp1 rdf:parseType=\"Resource\"> <rdf:value>Prop value</rdf:value> <ns2:Qual1>Qual1 value</ns2:Qual1> </ns1:QualProp1> </rdf:Description> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn item_options() {
            XmpMeta::register_namespace(NS1, "ns1").unwrap();
            XmpMeta::register_namespace(NS2, "ns2").unwrap();

            let mut m = XmpMeta::default();

            m.set_property(NS1, "QualProp1", &"Prop value".into())
                .unwrap();

            m.set_qualifier(
                NS1,
                "QualProp1",
                NS2,
                "Qual1",
                &XmpValue::from("Qual1 value").set_is_uri(true),
            )
            .unwrap();

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:ns1=\"ns:test1/\" xmlns:ns2=\"ns:test2/\"> <ns1:QualProp1 rdf:parseType=\"Resource\"> <rdf:value>Prop value</rdf:value> <ns2:Qual1 rdf:resource=\"Qual1 value\"/> </ns1:QualProp1> </rdf:Description> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn empty_struct_and_array() {
            XmpMeta::register_namespace(NS1, "ns1").unwrap();
            XmpMeta::register_namespace(NS2, "ns2").unwrap();

            let mut m = XmpMeta::default();

            m.set_property(NS1, "QualProp1", &"Prop value".into())
                .unwrap();

            m.set_qualifier(
                NS1,
                "QualProp1",
                NS2,
                "Qual1",
                &XmpValue::from("").set_is_struct(true),
            )
            .unwrap();

            m.set_qualifier(
                NS1,
                "QualProp1",
                NS2,
                "Qual2",
                &XmpValue::from("").set_is_array(true),
            )
            .unwrap();

            assert!(m
                .qualifier(NS1, "QualProp1", NS2, "Qual1")
                .unwrap()
                .is_struct());

            assert!(m
                .qualifier(NS1, "QualProp1", NS2, "Qual2")
                .unwrap()
                .is_array());
        }

        #[test]
        fn replace_with_empty_string() {
            XmpMeta::register_namespace(NS1, "ns1").unwrap();
            XmpMeta::register_namespace(NS2, "ns2").unwrap();

            let mut m = XmpMeta::default();

            m.set_property(NS1, "QualProp1", &"Prop value".into())
                .unwrap();

            m.set_qualifier(NS1, "QualProp1", NS2, "Qual1", &"Qual1 value".into())
                .unwrap();

            m.set_qualifier(NS1, "QualProp1", NS2, "Qual1", &"".into())
                .unwrap();

            assert_eq!(
                m.qualifier(NS1, "QualProp1", NS2, "Qual1").unwrap().value,
                ""
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            let err = m
                .set_qualifier(
                    NS1,
                    "QualProp1",
                    NS2,
                    "Qual1",
                    &XmpValue::from("Qual1 value").set_is_uri(true),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }

        #[test]
        fn error_empty_array_name() {
            let mut m = XmpMeta::default();

            let err = m
                .set_qualifier("ns1", "", "ns2", "CiAdrPcode", &"95110".into())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadXPath);
            assert_eq!(err.debug_message, "Empty property name");
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            let err = m
                .set_qualifier(
                    xmp_ns::IPTC_CORE,
                    "x\0x",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                    &XmpValue::from("95110"),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NulInRustString);
            assert_eq!(
                err.debug_message,
                "Unable to convert to C string because a NUL byte was found"
            );
        }
    }

    mod delete_qualifier {
        use std::str::FromStr;

        use crate::{
            tests::fixtures, xmp_ns, xmp_value::xmp_prop, XmpError, XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(fixtures::QUAL_EXAMPLE).unwrap();

            assert_eq!(
                m.qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual")
                    .unwrap(),
                XmpValue {
                    value: "Qual value".to_owned(),
                    options: xmp_prop::IS_QUALIFIER
                }
            );

            m.delete_qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual")
                .unwrap();

            assert_eq!(
                m.qualifier("ns:test1/", "QualProp1", "ns:test2/", "Qual"),
                None
            );
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            assert_eq!(
                m.delete_qualifier(
                    xmp_ns::IPTC_CORE,
                    "CreatorContactInfo",
                    xmp_ns::IPTC_CORE,
                    "CiAdrPcode",
                ),
                Err(XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                })
            );
        }

        #[test]
        fn error_empty_struct_name() {
            let mut m = XmpMeta::from_str(fixtures::QUAL_EXAMPLE).unwrap();

            assert_eq!(
                m.delete_qualifier(xmp_ns::IPTC_CORE, "", xmp_ns::IPTC_CORE, "CiAdrPcode"),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty property name".to_owned()
                })
            );
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::from_str(fixtures::QUAL_EXAMPLE).unwrap();

            assert_eq!(
                m.delete_qualifier(xmp_ns::IPTC_CORE, "x\0x", xmp_ns::IPTC_CORE, "CiAdrPcode"),
                Err(XmpError {
                    error_type: XmpErrorType::NulInRustString,
                    debug_message: "Unable to convert to C string because a NUL byte was found"
                        .to_owned()
                })
            );
        }
    }

    mod localized_text {
        use std::str::FromStr;

        use crate::{
            tests::fixtures::LOCALIZED_TEXT_EXAMPLE, xmp_ns, xmp_value::xmp_prop, XmpMeta,
        };

        #[test]
        fn happy_path() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();

            let (value, actual_lang) = m
                .localized_text(xmp_ns::DC, "title", None, "x-default")
                .unwrap();

            assert_eq!(value.value.trim(), "XMP - Extensible Metadata Platform");
            assert_eq!(value.options, xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS);
            assert_eq!(actual_lang, "x-default");

            let (value, actual_lang) = m
                .localized_text(xmp_ns::DC, "title", Some("x-default"), "x-default")
                .unwrap();

            assert_eq!(value.value.trim(), "XMP - Extensible Metadata Platform");
            assert_eq!(value.options, xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS);
            assert_eq!(actual_lang, "x-default");

            let (value, actual_lang) = m
                .localized_text(xmp_ns::DC, "title", Some("en"), "en-US")
                .unwrap();

            assert_eq!(
                value.value.trim(),
                "XMP - Extensible Metadata Platform (US English)"
            );
            assert_eq!(value.options, xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS);
            assert_eq!(actual_lang, "en-US");

            let (value, actual_lang) = m
                .localized_text(xmp_ns::DC, "title", Some("en-us"), "en-uk")
                .unwrap();

            assert_eq!(
                value.value.trim(),
                "XMP - Extensible Metadata Platform (US English)"
            );
            assert_eq!(value.options, xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS);
            assert_eq!(actual_lang, "en-US");

            let (value, actual_lang) = m
                .localized_text(xmp_ns::DC, "title", Some("fr"), "fr")
                .unwrap();

            assert_eq!(
                value.value.trim(),
                "XMP - Une Platforme Extensible pour les Métadonnées"
            );
            assert_eq!(value.options, xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS);
            assert_eq!(actual_lang, "fr");
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();

            assert_eq!(
                m.localized_text(xmp_ns::DC, "title", None, "x-default"),
                None
            );
        }

        #[test]
        fn empty_namespace() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(m.localized_text("", "CreatorTool", None, "x-default"), None);
        }

        #[test]
        fn empty_prop_name() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(m.localized_text(xmp_ns::XMP, "", None, "x-default"), None);
        }

        #[test]
        fn invalid_namespace() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(
                m.localized_text("\0", "CreatorTool", None, "x-default"),
                None,
            );
        }

        #[test]
        fn invalid_prop_name() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(m.localized_text(xmp_ns::XMP, "\0", None, "x-default"), None);
        }

        #[test]
        fn invalid_generic_lang() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(
                m.localized_text(xmp_ns::XMP, "title", Some("no-such-lang"), "x-default"),
                None
            );
        }

        #[test]
        fn invalid_specific_lang() {
            let m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();
            assert_eq!(
                m.localized_text(xmp_ns::XMP, "title", Some("x-default"), "no-such-lang"),
                None
            );
        }
    }

    mod set_localized_text {
        use std::str::FromStr;

        use crate::{
            tests::fixtures::LOCALIZED_TEXT_EXAMPLE, xmp_ns, xmp_value::xmp_prop, XmpError,
            XmpErrorType, XmpMeta, XmpValue,
        };

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::from_str(LOCALIZED_TEXT_EXAMPLE).unwrap();

            assert_eq!(
                m.localized_text(xmp_ns::DC, "title", None, "en-us")
                    .unwrap(),
                (
                    XmpValue {
                        value: "XMP - Extensible Metadata Platform (US English)".to_owned(),
                        options: xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS
                    },
                    "en-US".to_owned()
                )
            );

            m.set_localized_text(xmp_ns::DC, "title", None, "en-us", "XMP in Rust")
                .unwrap();

            assert_eq!(
                m.localized_text(xmp_ns::DC, "title", None, "en-us")
                    .unwrap(),
                (
                    XmpValue {
                        value: "XMP in Rust".to_owned(),
                        options: xmp_prop::HAS_LANG | xmp_prop::HAS_QUALIFIERS
                    },
                    "en-US".to_owned()
                )
            );
        }

        #[test]
        fn generic_lang() {
            let mut m = XmpMeta::default();

            const NS1: &str = "ns:test1/";

            m.set_localized_text(NS1, "AltText", None, "x-default", "default value")
                .unwrap();

            m.set_localized_text(NS1, "AltText", Some("en"), "en-us", "en-us value")
                .unwrap();

            // The `en-US` item is the only match for `en`, so it is updated (as is the
            // matching `x-default` item) and no `en-UK` item is created.
            m.set_localized_text(NS1, "AltText", Some("en"), "en-uk", "en-uk value")
                .unwrap();

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:ns1=\"ns:test1/\"> <ns1:AltText> <rdf:Alt> <rdf:li xml:lang=\"x-default\">en-uk value</rdf:li> <rdf:li xml:lang=\"en-US\">en-uk value</rdf:li> </rdf:Alt> </ns1:AltText> </rdf:Description> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();

            assert_eq!(
                m.set_localized_text(xmp_ns::DC, "title", None, "en-us", "XMP in Rust"),
                Err(XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                })
            );
        }

        #[test]
        fn error_empty_struct_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.set_localized_text(xmp_ns::XMP, "", None, "CiAdrPcode", "95110",),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty array name".to_owned()
                })
            );
        }

        #[test]
        fn error_nul_in_name() {
            let mut m = XmpMeta::default();

            assert_eq!(
                m.set_localized_text(xmp_ns::XMP, "x\0x", None, "en-US", "95110",),
                Err(XmpError {
                    error_type: XmpErrorType::BadXPath,
                    debug_message: "Empty array name".to_owned()
                })
            );
        }
    }

    mod sort {
        use crate::{xmp_ns, XmpError, XmpErrorType, XmpMeta};

        #[test]
        fn happy_path() {
            let mut m = XmpMeta::new().unwrap();

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            m.set_property_bool(xmp_ns::XMP_RIGHTS, "Marked", &true.into())
                .unwrap();

            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            println!("UNSORTED?\n\n{:#?}\n", m);

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\" xmlns:dcterms=\"http://purl.org/dc/terms/\"> <xmpRights:Marked>True</xmpRights:Marked> <dcterms:provenance>blah</dcterms:provenance> </rdf:Description> </rdf:RDF> </x:xmpmeta>");

            m.sort().unwrap();

            println!("SORTED?\n\n{:#?}\n", m);

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"> <dcterms:provenance>blah</dcterms:provenance> <xmpRights:Marked>True</xmpRights:Marked> </rdf:Description> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn empty() {
            let mut m = XmpMeta::new().unwrap();
            m.sort().unwrap();

            assert_eq!(m.to_string(), "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\"/> </rdf:RDF> </x:xmpmeta>");
        }

        #[test]
        fn init_fail() {
            let mut m = XmpMeta::new_fail();
            assert_eq!(
                m.sort().unwrap_err(),
                XmpError {
                    error_type: XmpErrorType::NoCppToolkit,
                    debug_message: "C++ XMP Toolkit not available".to_owned()
                }
            );
        }
    }

    mod name {
        use crate::{XmpErrorType, XmpMeta};

        #[test]
        fn default() {
            let m = XmpMeta::new().unwrap();
            assert_eq!(m.name(), "");
        }

        #[test]
        fn set() {
            let mut m = XmpMeta::new().unwrap();
            m.set_name("foo").unwrap();
            assert_eq!(m.name(), "foo");
        }

        #[test]
        fn init_fail_read() {
            let m = XmpMeta::new_fail();
            assert_eq!(m.name(), "");
        }

        #[test]
        fn init_fail_write() {
            let mut m = XmpMeta::new_fail();
            let err = m.set_name("foo").unwrap_err();
            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }
    }

    mod compose_array_index_path {
        use crate::{xmp_ns, XmpErrorType, XmpMeta};

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::compose_array_item_path(xmp_ns::XMP, "ArrayName", 4).unwrap(),
                "ArrayName[4]"
            );
        }

        #[test]
        fn last_item() {
            assert_eq!(
                XmpMeta::compose_array_item_path(xmp_ns::XMP, "ArrayName", XmpMeta::LAST_ITEM)
                    .unwrap(),
                "ArrayName[last()]"
            );
        }

        #[test]
        fn zero_index() {
            // This isn't technically allowed, but C++ XMP Toolkit doesn't flag it.
            assert_eq!(
                XmpMeta::compose_array_item_path(xmp_ns::XMP, "ArrayName", 0).unwrap(),
                "ArrayName[0]"
            );
        }

        #[test]
        fn negative_index() {
            let err = XmpMeta::compose_array_item_path(xmp_ns::XMP, "ArrayName", -4).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadParam);
            assert_eq!(err.debug_message, "Array index out of bounds");
        }
    }

    mod compose_lang_selector {
        use super::NS1;
        use crate::XmpMeta;

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::compose_lang_selector(NS1, "AltTextProp", "x-two").unwrap(),
                "AltTextProp[?xml:lang=\"x-two\"]"
            );
        }
    }

    mod compose_field_selector {
        use super::{NS1, NS2};
        use crate::XmpMeta;

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::compose_field_selector(NS1, "StructProp", NS2, "Field", Some("value"))
                    .unwrap(),
                "StructProp[ns2:Field=\"value\"]"
            );
        }

        #[test]
        fn no_default_value() {
            assert_eq!(
                XmpMeta::compose_field_selector(NS1, "StructProp", NS2, "Field", None).unwrap(),
                "StructProp[ns2:Field=\"\"]"
            );
        }
    }

    mod compose_qualifier_path {
        use crate::{xmp_ns, XmpMeta};

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::compose_qualifier_path(xmp_ns::XMP, "PropName", xmp_ns::XMP, "QualName")
                    .unwrap(),
                "PropName/?xmp:QualName"
            );
        }
    }

    mod compose_struct_field_path {
        use crate::{xmp_ns, XmpMeta};

        #[test]
        fn happy_path() {
            assert_eq!(
                XmpMeta::compose_struct_field_path(
                    xmp_ns::XMP,
                    "StructName",
                    xmp_ns::XMP,
                    "FieldName"
                )
                .unwrap(),
                "StructName/xmp:FieldName"
            );
        }
    }

    mod impl_clone {
        use crate::{tests::fixtures::*, xmp_ns, XmpMeta};

        #[test]
        fn clone() {
            let mut m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let clone = m.clone();

            m.set_property(xmp_ns::XMP, "Creator", &"(new creator)".into())
                .unwrap();

            assert_eq!(
                m.property(xmp_ns::XMP, "Creator").unwrap().value,
                "(new creator)"
            );
            assert_eq!(clone.property(xmp_ns::XMP, "Creator"), None);
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();

            #[allow(clippy::redundant_clone)]
            let clone = m.clone();

            assert_eq!(clone.property(xmp_ns::XMP, "Creator"), None);
        }
    }

    mod impl_debug {
        use crate::{tests::fixtures::*, XmpMeta};

        #[test]
        fn fmt() {
            let m = XmpMeta::from_file(fixture_path("Purple Square.psd")).unwrap();
            let s = format!("{:#?}", m);

            println!("Debug dump of XMP object follows:\n\n{}", s);
            assert!(s.starts_with("XMPMeta object \"\""));
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(format!("{:#?}", m), "(C++ XMP Toolkit unavailable)");
        }
    }

    mod impl_display {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, XmpMeta};

        #[test]
        fn simple_case() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                        m.to_string(),
                        "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\" xmlns:Iptc4xmpCore=\"http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/\"> <xmpRights:Marked>True</xmpRights:Marked> <Iptc4xmpCore:CreatorContactInfo rdf:parseType=\"Resource\"> <Iptc4xmpCore:CiAdrPcode>98110</Iptc4xmpCore:CiAdrPcode> <Iptc4xmpCore:CiAdrCtry>US</Iptc4xmpCore:CiAdrCtry> </Iptc4xmpCore:CreatorContactInfo> </rdf:Description> </rdf:RDF> </x:xmpmeta>"
                    );
        }

        #[test]
        fn purple_square_default_options() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            assert_eq!(
                        m.to_string(),
                        "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 6.0.0\"> <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"> <rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmlns:xmpMM=\"http://ns.adobe.com/xap/1.0/mm/\" xmlns:tiff=\"http://ns.adobe.com/tiff/1.0/\" xmlns:exif=\"http://ns.adobe.com/exif/1.0/\" xmlns:photoshop=\"http://ns.adobe.com/photoshop/1.0/\" xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\" xmlns:pdfx=\"http://ns.adobe.com/pdfx/1.3/\" xmlns:xmpRights=\"http://ns.adobe.com/xap/1.0/rights/\"> <dc:format>application/vnd.adobe.photoshop</dc:format> <dc:description> <rdf:Alt> <rdf:li xml:lang=\"x-default\">a test file (öäüßÖÄÜ€中文)</rdf:li> </rdf:Alt> </dc:description> <dc:title> <rdf:Alt> <rdf:li xml:lang=\"x-default\">Purple Square</rdf:li> </rdf:Alt> </dc:title> <dc:creator> <rdf:Seq> <rdf:li>Llywelyn</rdf:li> </rdf:Seq> </dc:creator> <dc:subject> <rdf:Bag> <rdf:li>purple</rdf:li> <rdf:li>square</rdf:li> <rdf:li>Stefan</rdf:li> <rdf:li>XMP</rdf:li> <rdf:li>XMPFiles</rdf:li> <rdf:li>test</rdf:li> </rdf:Bag> </dc:subject> <xmp:CreatorTool>Adobe Photoshop CS2 Windows</xmp:CreatorTool> <xmp:CreateDate>2006-04-25T15:32:01+02:00</xmp:CreateDate> <xmp:ModifyDate>2006-04-27T15:38:36.655+02:00</xmp:ModifyDate> <xmp:MetadataDate>2006-04-26T16:47:10+02:00</xmp:MetadataDate> <xmpMM:DocumentID>uuid:FE607D9B5FD4DA118B7787757E22306B</xmpMM:DocumentID> <xmpMM:InstanceID>uuid:BF664E7B33D5DA119129F691B53239AD</xmpMM:InstanceID> <tiff:Orientation>1</tiff:Orientation> <tiff:XResolution>720000/10000</tiff:XResolution> <tiff:YResolution>720000/10000</tiff:YResolution> <tiff:ResolutionUnit>2</tiff:ResolutionUnit> <tiff:NativeDigest>256,257,258,259,262,274,277,284,530,531,282,283,296,301,318,319,529,532,306,270,271,272,305,315,33432;6F0EC2A1D6ADFA4DF4BB00D7C83AFAC0</tiff:NativeDigest> <exif:PixelXDimension>200</exif:PixelXDimension> <exif:PixelYDimension>200</exif:PixelYDimension> <exif:ColorSpace>-1</exif:ColorSpace> <exif:NativeDigest>36864,40960,40961,37121,37122,40962,40963,37510,40964,36867,36868,33434,33437,34850,34852,34855,34856,37377,37378,37379,37380,37381,37382,37383,37384,37385,37386,37396,41483,41484,41486,41487,41488,41492,41493,41495,41728,41729,41730,41985,41986,41987,41988,41989,41990,41991,41992,41993,41994,41995,41996,42016,0,2,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,22,23,24,25,26,27,28,30;D891A8B493E755131A3267739F6277DB</exif:NativeDigest> <photoshop:ColorMode>3</photoshop:ColorMode> <photoshop:ICCProfile>Dell 1905FP Color Profile</photoshop:ICCProfile> <photoshop:CaptionWriter>Stefan</photoshop:CaptionWriter> <photoshop:History/> <pdf:Keywords>\"XMP  metadata  schema XML RDF\"</pdf:Keywords> <pdf:Copyright>2005 Adobe Systems Inc.</pdf:Copyright> <pdfx:Copyright>2005 Adobe Systems Inc.</pdfx:Copyright> <xmpRights:Marked>False</xmpRights:Marked> </rdf:Description> </rdf:RDF> </x:xmpmeta>"
                    );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                m.to_string(),
                "ERROR (NoCppToolkit): C++ XMP Toolkit not available"
            );
        }
    }

    mod impl_display_alternate {
        use std::str::FromStr;

        use pretty_assertions::assert_eq;

        use crate::{tests::fixtures::*, XmpMeta};

        #[test]
        fn simple_case() {
            let m = XmpMeta::from_str(STRUCT_EXAMPLE).unwrap();

            assert_eq!(
                r###"XmpMeta {
    @name: "",
    xmpRights: schema {
        @ns: "http://ns.adobe.com/xap/1.0/rights/",
        Marked: "True",
    },
    Iptc4xmpCore: schema {
        @ns: "http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/",
        CreatorContactInfo: struct {
            CiAdrPcode: "98110",
            CiAdrCtry: "US",
        },
    },
}"###,
                format!("{m:#}"),
            );
        }

        #[test]
        fn purple_square() {
            let m = XmpMeta::from_str(PURPLE_SQUARE_XMP).unwrap();

            dbg!(&m);

            assert_eq!(
                r###"XmpMeta {
    @name: "",
    dc: schema {
        @ns: "http://purl.org/dc/elements/1.1/",
        format: "application/vnd.adobe.photoshop",
        description: array ordered alt_text {
            @items: [
                qualified {
                    @value: "a test file (öäüßÖÄÜ€中文)",
                    ?xml:lang: qualifier {
                        @value: "x-default",
                    },
                },
            ],
        },
        title: array ordered alt_text {
            @items: [
                qualified {
                    @value: "Purple Square",
                    ?xml:lang: qualifier {
                        @value: "x-default",
                    },
                },
            ],
        },
        creator: array ordered {
            @items: [
                "Llywelyn",
            ],
        },
        subject: array {
            @items: [
                "purple",
                "square",
                "Stefan",
                "XMP",
                "XMPFiles",
                "test",
            ],
        },
    },
    xmp: schema {
        @ns: "http://ns.adobe.com/xap/1.0/",
        CreatorTool: "Adobe Photoshop CS2 Windows",
        CreateDate: "2006-04-25T15:32:01+02:00",
        ModifyDate: "2006-04-27T15:38:36.655+02:00",
        MetadataDate: "2006-04-26T16:47:10+02:00",
    },
    xmpMM: schema {
        @ns: "http://ns.adobe.com/xap/1.0/mm/",
        DocumentID: "uuid:FE607D9B5FD4DA118B7787757E22306B",
        InstanceID: "uuid:BF664E7B33D5DA119129F691B53239AD",
    },
    tiff: schema {
        @ns: "http://ns.adobe.com/tiff/1.0/",
        Orientation: "1",
        XResolution: "720000/10000",
        YResolution: "720000/10000",
        ResolutionUnit: "2",
        NativeDigest: "256,257,258,259,262,274,277,284,530,531,282,283,296,301,318,319,529,532,306,270,271,272,305,315,33432;6F0EC2A1D6ADFA4DF4BB00D7C83AFAC0",
    },
    exif: schema {
        @ns: "http://ns.adobe.com/exif/1.0/",
        PixelXDimension: "200",
        PixelYDimension: "200",
        ColorSpace: "-1",
        NativeDigest: "36864,40960,40961,37121,37122,40962,40963,37510,40964,36867,36868,33434,33437,34850,34852,34855,34856,37377,37378,37379,37380,37381,37382,37383,37384,37385,37386,37396,41483,41484,41486,41487,41488,41492,41493,41495,41728,41729,41730,41985,41986,41987,41988,41989,41990,41991,41992,41993,41994,41995,41996,42016,0,2,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,22,23,24,25,26,27,28,30;D891A8B493E755131A3267739F6277DB",
    },
    photoshop: schema {
        @ns: "http://ns.adobe.com/photoshop/1.0/",
        ColorMode: "3",
        ICCProfile: "Dell 1905FP Color Profile",
        CaptionWriter: "Stefan",
        History: "",
    },
    pdf: schema {
        @ns: "http://ns.adobe.com/pdf/1.3/",
        Keywords: "\"XMP  metadata  schema XML RDF\"",
        Copyright: "2005 Adobe Systems Inc.",
    },
    pdfx: schema {
        @ns: "http://ns.adobe.com/pdfx/1.3/",
        Copyright: "2005 Adobe Systems Inc.",
    },
    xmpRights: schema {
        @ns: "http://ns.adobe.com/xap/1.0/rights/",
        Marked: "False",
    },
}"###,
                format!("{m:#}")
            );
        }

        #[test]
        fn init_fail() {
            let m = XmpMeta::new_fail();
            assert_eq!(
                format!("{m:#}"),
                "ERROR (NoCppToolkit): C++ XMP Toolkit not available"
            );
        }
    }

    mod impl_send {
        use std::str::FromStr;

        use crate::{tests::fixtures::*, XmpMeta, XmpValue};

        #[test]
        fn happy_path() {
            use std::thread;

            let other_thread = thread::spawn(|| XmpMeta::from_str(PURPLE_SQUARE_XMP));

            let result = other_thread.join().unwrap();
            let m = result.unwrap();

            assert_eq!(
                m.property("http://ns.adobe.com/xap/1.0/", "CreatorTool")
                    .unwrap(),
                XmpValue {
                    value: "Adobe Photoshop CS2 Windows".to_owned(),
                    options: 0
                }
            );

            assert_eq!(
                m.property("http://ns.adobe.com/photoshop/1.0/", "ICCProfile")
                    .unwrap(),
                XmpValue {
                    value: "Dell 1905FP Color Profile".to_owned(),
                    options: 0
                }
            );

            assert!(m
                .property("http://ns.adobe.com/photoshop/1.0/", "ICCProfilx")
                .is_none());
        }
    }

    // Test case for https://github.com/adobe/xmp-toolkit-rs/issues/258:
    // Creating struct and array nodes requires passing a null value to C++.
    mod issue_258 {
        use crate::{XmpMeta, XmpValue};

        const ABL_FR: &str = "https://ns.ableton.com/xmp/fs-resources/1.0/";

        #[test]
        fn array_of_structs_containing_arrays() {
            XmpMeta::register_namespace(ABL_FR, "ablFR").unwrap();

            let mut m = XmpMeta::new().unwrap();

            m.append_array_item(
                ABL_FR,
                &XmpValue::from("items").set_is_array(true),
                &XmpValue::from("").set_is_struct(true),
            )
            .unwrap();

            let item_path = XmpMeta::compose_array_item_path(ABL_FR, "items", 1).unwrap();

            m.set_struct_field(
                ABL_FR,
                &item_path,
                ABL_FR,
                "filePath",
                &"Clap Beholder 1.wav".into(),
            )
            .unwrap();

            m.set_struct_field(
                ABL_FR,
                &item_path,
                ABL_FR,
                "keywords",
                &XmpValue::from("").set_is_array(true),
            )
            .unwrap();

            let keywords_path =
                XmpMeta::compose_struct_field_path(ABL_FR, &item_path, ABL_FR, "keywords").unwrap();

            for keyword in ["Creator|Native Instruments", "Drums|Clap"] {
                m.append_array_item(
                    ABL_FR,
                    &XmpValue::from(keywords_path.as_str()).set_is_array(true),
                    &keyword.into(),
                )
                .unwrap();
            }

            assert_eq!(m.array_len(ABL_FR, "items"), 1);
            assert!(m.property(ABL_FR, &item_path).unwrap().is_struct());

            assert_eq!(
                m.struct_field(ABL_FR, &item_path, ABL_FR, "filePath")
                    .unwrap()
                    .value,
                "Clap Beholder 1.wav"
            );

            let keywords: Vec<String> = m
                .property_array(ABL_FR, &keywords_path)
                .map(|keyword| keyword.value)
                .collect();

            assert_eq!(keywords, ["Creator|Native Instruments", "Drums|Clap"]);
        }
    }

    // Test case for https://github.com/adobe/xmp-toolkit-rs/issues/266:
    // `XmpMeta::localized_text` doesn't look for partial matches by generic
    // language.
    mod issue_266 {
        use crate::{xmp_ns, XmpMeta};

        fn title(
            meta: &XmpMeta,
            generic_lang: Option<&str>,
            specific_lang: &str,
        ) -> (String, String) {
            let (value, actual_lang) = meta
                .localized_text(xmp_ns::DC, "title", generic_lang, specific_lang)
                .unwrap();

            (value.value, actual_lang)
        }

        fn meta_with_en_and_es_titles() -> XmpMeta {
            let mut meta = XmpMeta::new().unwrap();

            meta.set_localized_text(xmp_ns::DC, "title", Some("en"), "en-US", "The Title")
                .unwrap();

            meta.set_localized_text(xmp_ns::DC, "title", Some("es"), "es-ES", "El Título")
                .unwrap();

            meta
        }

        #[test]
        fn get_matches_generic_lang() {
            let meta = meta_with_en_and_es_titles();

            let spanish = ("El Título".to_owned(), "es-ES".to_owned());
            let default = ("The Title".to_owned(), "x-default".to_owned());

            assert_eq!(title(&meta, Some("es"), "es-ES"), spanish);
            assert_eq!(title(&meta, Some("es"), "es-AR"), spanish);

            // Without a usable generic language, the `x-default` item is chosen.
            assert_eq!(title(&meta, None, "es-AR"), default);
            assert_eq!(title(&meta, Some(""), "es-AR"), default);
            assert_eq!(title(&meta, Some("fr"), "fr-CA"), default);
        }

        #[test]
        fn set_updates_single_generic_match() {
            let mut meta = meta_with_en_and_es_titles();

            // `es-ES` is the only match for `es`, so that item is updated and no
            // `es-AR` item is created.
            meta.set_localized_text(xmp_ns::DC, "title", Some("es"), "es-AR", "Otro Título")
                .unwrap();

            assert_eq!(meta.array_len(xmp_ns::DC, "title"), 3);

            assert_eq!(
                title(&meta, None, "es-ES"),
                ("Otro Título".to_owned(), "es-ES".to_owned())
            );

            assert_eq!(
                title(&meta, None, "x-default"),
                ("The Title".to_owned(), "x-default".to_owned())
            );
        }

        #[test]
        fn set_without_generic_lang_adds_item() {
            let mut meta = meta_with_en_and_es_titles();

            meta.set_localized_text(xmp_ns::DC, "title", None, "es-AR", "Otro Título")
                .unwrap();

            assert_eq!(meta.array_len(xmp_ns::DC, "title"), 4);

            assert_eq!(
                title(&meta, None, "es-ES"),
                ("El Título".to_owned(), "es-ES".to_owned())
            );

            assert_eq!(
                title(&meta, None, "es-AR"),
                ("Otro Título".to_owned(), "es-AR".to_owned())
            );
        }
    }
}
