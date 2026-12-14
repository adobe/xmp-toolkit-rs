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

use std::{ffi::CString, path::Path};

use crate::{ffi, XmpError, XmpErrorType, XmpMeta, XmpResult};

/// Provides access to the main (document-level) metadata in many file formats.
///
/// This provides convenient access to the main, or document level, XMP for a
/// file. Use it to obtain metadata from a file, which you can then manipulate
/// with the [`XmpMeta`] struct and to write new or changed metadata back out
/// to a file.
///
/// The functions allow you to open a file, read and write the metadata, then
/// close the file. While open, portions of the file might be maintained in RAM
/// data structures. Memory usage can vary considerably depending on file format
/// and access options.
///
/// A file can be opened for read-only or read-write access, with typical
/// exclusion for both modes.
///
/// To access metadata in something other than a file on disk (an in-memory
/// buffer, for example), see [`XmpStream`].
///
/// [`XmpStream`]: crate::XmpStream
pub struct XmpFile {
    pub(crate) f: *mut ffi::CXmpFile,
}

impl Drop for XmpFile {
    fn drop(&mut self) {
        unsafe {
            ffi::CXmpFileDrop(self.f);
        }
    }
}

impl XmpFile {
    /// Creates a new file struct that is associated with no file.
    ///
    /// An error result from this function is unlikely but possible
    /// if, for example, the C++ XMP Toolkit fails to initialize or
    /// reports an out-of-memory condition.
    pub fn new() -> XmpResult<XmpFile> {
        let mut err = ffi::CXmpError::default();
        let f = unsafe { ffi::CXmpFileNew(&mut err) };
        XmpError::raise_from_c(&err)?;

        Ok(XmpFile { f })
    }

    /// Opens a file for the requested forms of metadata access.
    ///
    /// Opening the file, at a minimum, causes the raw XMP packet to be read
    /// from the file. If the file handler supports legacy metadata
    /// reconciliation then legacy metadata is also read, unless
    /// `kXMPFiles_OpenOnlyXMP` is passed.
    ///
    /// If the file is opened for read-only access (passing
    /// [`OpenFileOptions::for_read`]), the disk file is closed
    /// immediately after reading the data from it; the `XMPFile` struct,
    /// however, remains in the open state until `drop` is called.
    ///
    /// If you update the XMP, you must call [`XmpFile::put_xmp`] before the
    /// struct is dropped; if you do not, any pending updates are lost.
    ///
    /// Typically, the XMP is not parsed and legacy reconciliation is not
    /// performed until [`XmpFile::xmp`] is called, but this is not
    /// guaranteed. Specific file handlers might do earlier parsing of the
    /// XMP. Delayed parsing and early disk file close for read-only
    /// access are optimizations to help clients implementing file browsers, so
    /// that they can access the file briefly and possibly display a
    /// thumbnail, then postpone more expensive XMP processing until later.
    ///
    /// ## Arguments
    ///
    /// * `path`: The path for the file.
    ///
    /// * `flags`: A set of option flags that describe the desired access. By
    ///   default ([`OpenFileOptions::default`]), the file is opened for
    ///   read-only access and the format handler decides on the level of
    ///   reconciliation that will be performed. See [`OpenFileOptions`] for
    ///   other options.
    pub fn open_file<P: AsRef<Path>>(&mut self, path: P, flags: OpenFileOptions) -> XmpResult<()> {
        if let Some(c_path) = path_to_cstr(path.as_ref()) {
            let mut err = ffi::CXmpError::default();

            unsafe {
                ffi::CXmpFileOpen(self.f, &mut err, c_path.as_ptr(), flags.options);
            }

            XmpError::raise_from_c(&err)
        } else {
            Err(XmpError {
                error_type: XmpErrorType::BadParam,
                debug_message: "Could not convert path to C string".to_owned(),
            })
        }
    }

    /// Retrieves the XMP metadata from an open file.
    ///
    /// If no XMP is present, will return `None`.
    pub fn xmp(&mut self) -> Option<XmpMeta> {
        self.try_xmp().unwrap_or_default()
    }

    /// Retrieves the XMP metadata from an open file, reporting any error that
    /// occurred.
    pub(crate) fn try_xmp(&mut self) -> XmpResult<Option<XmpMeta>> {
        let mut err = ffi::CXmpError::default();
        let m = unsafe { ffi::CXmpFileGetXmp(self.f, &mut err) };
        XmpError::raise_from_c(&err)?;

        Ok(if m.is_null() {
            None
        } else {
            Some(XmpMeta { m: Some(m) })
        })
    }

    /// Reports whether this file can be updated with a specific XMP packet.
    ///
    /// Use this function to determine if the file can probably be updated with
    /// a given set of XMP metadata. This depends on the size of the packet,
    /// the options with which the file was opened, and the capabilities of
    /// the handler for the file format. The function obtains the length of
    /// the serialized packet for the provided XMP, but does not keep it or
    /// modify it, and does not cause the file to be written when closed.
    pub fn can_put_xmp(&self, meta: &XmpMeta) -> bool {
        if let Some(m) = meta.m {
            unsafe { ffi::CXmpFileCanPutXmp(self.f, m) != 0 }
        } else {
            false
        }
    }

    /// Updates the XMP metadata in this object without writing out the file.
    ///
    /// This function supplies new XMP for the file. However, the disk file is
    /// not written until the struct is closed with [`XmpFile::close`].
    /// The options provided when the file was opened determine if
    /// reconciliation is done with other forms of metadata.
    pub fn put_xmp(&mut self, meta: &XmpMeta) -> XmpResult<()> {
        if let Some(m) = meta.m {
            let mut err = ffi::CXmpError::default();
            unsafe { ffi::CXmpFilePutXmp(self.f, &mut err, m) };
            XmpError::raise_from_c(&err)
        } else {
            Err(crate::xmp_meta::no_cpp_toolkit())
        }
    }

    /// Explicitly closes an opened file.
    ///
    /// Performs any necessary output to the file and closes it. Files that are
    /// opened for update are written to only when closing.
    ///
    /// If the file is opened for read-only access (passing
    /// [`OpenFileOptions::for_read`]), the disk file is closed
    /// immediately after reading the data from it; the `XMPFile`
    /// struct, however, remains in the open state. You must call
    /// [`XmpFile::close`] when finished using it. Other methods, such as
    /// [`XmpFile::xmp`], can only be used between the
    /// [`XmpFile::open_file`] and [`XmpFile::close`] calls. The `XMPFile`
    /// destructor does not call [`XmpFile::close`]; if the struct is
    /// dropped without closing, any pending updates are lost.
    ///
    /// If the file is opened for update (passing
    /// [`OpenFileOptions::for_update`]), the disk file remains open until
    /// [`XmpFile::close`] is called. The disk file is only updated once,
    /// when [`XmpFile::close`] is called, regardless of how many calls are
    /// made to [`XmpFile::put_xmp`].
    ///
    /// IMPORTANT: The original design of this API did not include any
    /// error reporting, so this function ignores any error that may be
    /// reported by the C++ XMP Toolkit. Use [`XmpFile::try_close`] to
    /// receive any error reporting.
    pub fn close(&mut self) {
        let _ = self.try_close();
        // Ignore error for backward compatibility.
        // If you want to see the error, use try_close().
    }

    /// Explicitly closes an opened file.
    ///
    /// Performs any necessary output to the file and closes it. Files that are
    /// opened for update are written to only when closing.
    ///
    /// If the file is opened for read-only access (passing
    /// [`OpenFileOptions::for_read`]), the disk file is closed
    /// immediately after reading the data from it; the `XMPFile`
    /// struct, however, remains in the open state. You must call
    /// [`XmpFile::close`] when finished using it. Other methods, such as
    /// [`XmpFile::xmp`], can only be used between the
    /// [`XmpFile::open_file`] and [`XmpFile::close`] calls. The `XMPFile`
    /// destructor does not call [`XmpFile::close`]; if the struct is
    /// dropped without closing, any pending updates are lost.
    ///
    /// If the file is opened for update (passing
    /// [`OpenFileOptions::for_update`]), the disk file remains open until
    /// [`XmpFile::close`] is called. The disk file is only updated once,
    /// when [`XmpFile::close`] is called, regardless of how many calls are
    /// made to [`XmpFile::put_xmp`].
    pub fn try_close(&mut self) -> XmpResult<()> {
        let mut err = ffi::CXmpError::default();
        unsafe { ffi::CXmpFileClose(self.f, &mut err) };
        XmpError::raise_from_c(&err)
    }
}

/// Option flags for [`XmpFile::open_file`], [`XmpStream::open_for_read`], and
/// [`XmpStream::open_for_update`].
///
/// Invoke by calling [`OpenFileOptions::default`] and then calling methods
/// on this struct to add options as needed.
///
/// [`XmpStream::open_for_read`]: crate::XmpStream::open_for_read
/// [`XmpStream::open_for_update`]: crate::XmpStream::open_for_update
#[derive(Default)]
pub struct OpenFileOptions {
    pub(crate) options: u32,
}

impl OpenFileOptions {
    /// Open for read-only access.
    ///
    /// See `kXMPFiles_OpenForRead` constant in C++ SDK.
    pub fn for_read(mut self) -> Self {
        self.options |= 0x00000001;
        self
    }

    /// Open for reading and writing.
    ///
    /// See `kXMPFiles_OpenForUpdate` constant in C++ SDK.
    pub fn for_update(mut self) -> Self {
        self.options |= 0x00000002;
        self
    }

    /// Only the XMP is wanted.
    ///
    /// This allows space/time optimizations.
    ///
    /// See `kXMPFiles_OpenOnlyXMP` constant in C++ SDK.
    pub fn only_xmp(mut self) -> Self {
        self.options |= 0x00000004;
        self
    }

    /// Force use of the given handler (format).
    ///
    /// Do not even verify the format.
    ///
    /// See `kXMPFiles_ForceGivenHandler` constant in C++ SDK.
    pub fn force_given_handler(mut self) -> Self {
        self.options |= 0x00000008;
        self
    }

    /// Be strict about only attempting to use the designated file handler.
    ///
    /// Do not fall back to other handlers.
    ///
    /// See `kXMPFiles_OpenStrictly` constant in C++ SDK.
    pub fn strict(mut self) -> Self {
        self.options |= 0x00000010;
        self
    }

    /// Require the use of a smart handler.
    ///
    /// See `kXMPFiles_OpenUseSmartHandler` constant in C++ SDK.
    pub fn use_smart_handler(mut self) -> Self {
        self.options |= 0x00000020;
        self
    }

    /// Force packet scanning.
    ///
    /// Do not use a smart handler.
    ///
    /// See `kXMPFiles_OpenUsePacketScanning` constant in C++ SDK.
    pub fn use_packet_scanning(mut self) -> Self {
        self.options |= 0x00000040;
        self
    }

    /// Only packet scan files "known" to need scanning.
    ///
    /// See `kXMPFiles_OpenLimitedScanning` constant in C++ SDK.
    pub fn limited_scanning(mut self) -> Self {
        self.options |= 0x00000080;
        self
    }

    /// Attempt to repair a file opened for update.
    ///
    /// Default is to not open (throw an exception).
    ///
    /// See `kXMPFiles_OpenRepairFile` constant in C++ SDK.
    pub fn repair_file(mut self) -> Self {
        self.options |= 0x00000100;
        self
    }

    /// When updating a file, spend the effort necessary to optimize file
    /// layout.
    ///
    /// See `kXMPFiles_OptimizeFileLayout` constant in C++ SDK.
    pub fn optimize_file_layout(mut self) -> Self {
        self.options |= 0x00000200;
        self
    }
}

fn path_to_cstr(path: &Path) -> Option<CString> {
    path.to_str()
        .and_then(|path_str| CString::new(path_str).ok())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]
    #![allow(clippy::unwrap_used)]

    use tempfile::tempdir;

    use crate::{
        tests::fixtures::*, xmp_ns, OpenFileOptions, XmpDateTime, XmpFile, XmpMeta, XmpValue,
    };

    #[test]
    fn open_and_edit_file() {
        let tempdir = tempdir().unwrap();
        let purple_square = temp_copy_of_fixture(tempdir.path(), "Purple Square.psd");

        {
            let mut f = XmpFile::new().unwrap();

            assert!(f
                .open_file(
                    &purple_square,
                    OpenFileOptions::default().for_update().use_smart_handler()
                )
                .is_ok());

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let mut m = f.xmp().unwrap();
            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            assert!(m.contains_property("http://purl.org/dc/terms/", "provenance"));
            assert!(!m.contains_property("http://purl.org/dc/terms/", "provenancx"));

            if m.contains_property(xmp_ns::XMP, "MetadataDate") {
                let updated_time = XmpDateTime::current().unwrap();
                m.set_property_date(xmp_ns::XMP, "MetadataDate", &updated_time.into())
                    .unwrap();
            }

            assert!(f.can_put_xmp(&m));
            f.put_xmp(&m).unwrap();

            f.close();
        }

        // Let's make sure we actually wrote to the file.
        {
            let mut f = XmpFile::new().unwrap();

            assert!(f
                .open_file(
                    &purple_square,
                    OpenFileOptions::default().for_update().use_smart_handler()
                )
                .is_ok());

            let m = f.xmp().unwrap();

            assert_eq!(
                m.property("http://purl.org/dc/terms/", "provenance")
                    .unwrap(),
                XmpValue {
                    value: "blah".to_owned(),
                    options: 0
                }
            );
            assert_eq!(m.property("http://purl.org/dc/terms/", "provenancx"), None);
        }
    }

    mod open_file {
        use std::path::PathBuf;

        use crate::{OpenFileOptions, XmpErrorType, XmpFile};

        #[test]
        fn no_handler() {
            // C++ XMP Toolkit declines to scan this file for XMP because of its
            // extension, but doesn't report an error when it does so.
            let mut f = XmpFile::new().unwrap();

            let err = f
                .open_file(
                    crate::tests::fixtures::fixture_path("no_xmp.txt"),
                    OpenFileOptions::default().limited_scanning(),
                )
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoFileHandler);
            assert_eq!(err.debug_message, "No file handler available for file");
        }

        #[test]
        fn file_not_found() {
            let mut f = XmpFile::new().unwrap();
            let bad_path = PathBuf::from("doesnotexist.jpg");

            let err = f
                .open_file(&bad_path, OpenFileOptions::default())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoFile);
        }

        #[test]
        fn cant_convert_path() {
            let mut f = XmpFile::new().unwrap();
            let bad_path = PathBuf::from("doesn\0texist.jpg");

            let err = f
                .open_file(&bad_path, OpenFileOptions::default())
                .unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::BadParam);
            assert_eq!(err.debug_message, "Could not convert path to C string");
        }
    }

    mod get_xmp {
        use crate::{tests::fixtures::*, OpenFileOptions, XmpFile};

        #[test]
        fn no_xmp_in_file() {
            let mut f = XmpFile::new().unwrap();

            let no_xmp = fixture_path("no_xmp.txt");
            assert!(f.open_file(&no_xmp, OpenFileOptions::default()).is_ok());

            let opt_m = f.xmp();
            assert!(opt_m.is_none());
        }
    }

    mod can_put_xmp {
        use tempfile::tempdir;

        use crate::{tests::fixtures::*, OpenFileOptions, XmpFile, XmpMeta};

        #[test]
        fn no_xmp_in_file() {
            let tempdir = tempdir().unwrap();
            let no_xmp = temp_copy_of_fixture(tempdir.path(), "no_xmp.txt");

            let mut f = XmpFile::new().unwrap();
            assert!(f
                .open_file(&no_xmp, OpenFileOptions::default().for_update())
                .is_ok());

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let mut m = XmpMeta::new().unwrap();
            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            assert!(!f.can_put_xmp(&m));
        }

        #[test]
        fn init_fail() {
            let tempdir = tempdir().unwrap();
            let no_xmp = temp_copy_of_fixture(tempdir.path(), "no_xmp.txt");

            let mut f = XmpFile::new().unwrap();
            assert!(f
                .open_file(&no_xmp, OpenFileOptions::default().for_update())
                .is_ok());

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let m = XmpMeta::new_fail();
            assert!(!f.can_put_xmp(&m));
        }
    }

    mod put_xmp {
        use tempfile::tempdir;

        use crate::{tests::fixtures::*, OpenFileOptions, XmpErrorType, XmpFile, XmpMeta};

        #[test]
        fn no_xmp_in_file() {
            let tempdir = tempdir().unwrap();
            let no_xmp = temp_copy_of_fixture(tempdir.path(), "no_xmp.txt");

            let mut f = XmpFile::new().unwrap();
            assert!(f
                .open_file(&no_xmp, OpenFileOptions::default().for_update())
                .is_ok());

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let mut m = XmpMeta::new().unwrap();
            m.set_property("http://purl.org/dc/terms/", "provenance", &"blah".into())
                .unwrap();

            let err = f.put_xmp(&m).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::Unavailable);
            assert_eq!(err.debug_message, "XMPFiles::PutXMP - Can't inject XMP");
        }

        #[test]
        fn init_fail() {
            let tempdir = tempdir().unwrap();
            let no_xmp = temp_copy_of_fixture(tempdir.path(), "no_xmp.txt");

            let mut f = XmpFile::new().unwrap();
            assert!(f
                .open_file(&no_xmp, OpenFileOptions::default().for_update())
                .is_ok());

            XmpMeta::register_namespace("http://purl.org/dc/terms/", "dcterms").unwrap();

            let m = XmpMeta::new_fail();
            let err = f.put_xmp(&m).unwrap_err();

            assert_eq!(err.error_type, XmpErrorType::NoCppToolkit);
        }
    }

    // Test case for https://github.com/adobe/xmp-toolkit-rs/issues/230:
    // Updating the XMP data of same image concurrently aborts the entire process.
    //
    // Windows version of C++ XMP Toolkit reports errors with simultaneous file
    // access, so this test is disabled on Windows.
    #[cfg(not(windows))]
    mod issue_230 {
        use std::thread::sleep;

        use futures::stream::StreamExt;
        use rand::{rng, RngExt};
        use tempfile::tempdir;
        use tokio::task::spawn_blocking;
        use tokio_macros::test;

        use crate::{
            tests::fixtures::temp_copy_of_fixture, xmp_ns::TIFF, OpenFileOptions, XmpFile, XmpMeta,
            XmpValue,
        };

        #[test(flavor = "multi_thread")]
        async fn original_bug() {
            let tempdir: tempfile::TempDir = tempdir().unwrap();
            let image2 = temp_copy_of_fixture(tempdir.path(), "image2.jpg");

            let mut handles = Vec::new();

            for _ in 0..2 {
                let image2 = image2.clone();

                let handle = spawn_blocking(move || {
                    let flip = rng().random_range(1..=8);

                    let (mut xmp_file, mut meta) = open_file(&image2);

                    sleep(std::time::Duration::from_secs(3));
                    update(&mut meta, flip);

                    sleep(std::time::Duration::from_secs(3));
                    write_to_file(&mut xmp_file, &meta);
                });

                handles.push(handle);
            }

            futures::stream::iter(handles)
                .buffer_unordered(4)
                .collect::<Vec<_>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
        }

        #[test(flavor = "multi_thread")]
        async fn new_api_try_close() {
            let tempdir: tempfile::TempDir = tempdir().unwrap();
            let image2 = temp_copy_of_fixture(tempdir.path(), "image2.jpg");

            let mut handles = Vec::new();

            for _ in 0..2 {
                let image2 = image2.clone();

                let handle = spawn_blocking(move || {
                    let flip = rng().random_range(1..=8);

                    let (mut xmp_file, mut meta) = open_file(&image2);

                    sleep(std::time::Duration::from_secs(3));
                    update(&mut meta, flip);

                    sleep(std::time::Duration::from_secs(3));
                    write_to_file_try_close(&mut xmp_file, &meta);
                });

                handles.push(handle);
            }

            futures::stream::iter(handles)
                .buffer_unordered(4)
                .collect::<Vec<_>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
        }

        fn open_file(path: impl AsRef<std::path::Path>) -> (XmpFile, XmpMeta) {
            let path = path.as_ref();

            let mut xmp_file = XmpFile::new().unwrap();

            xmp_file
                .open_file(
                    path,
                    OpenFileOptions::default()
                        .only_xmp()
                        .for_update()
                        .use_smart_handler(),
                )
                .or_else(|_| {
                    xmp_file.open_file(
                        path,
                        OpenFileOptions::default()
                            .only_xmp()
                            .for_update()
                            .use_packet_scanning(),
                    )
                })
                .unwrap();

            let xmp = xmp_file.xmp().unwrap_or(XmpMeta::new().unwrap());

            (xmp_file, xmp)
        }

        fn update(meta: &mut XmpMeta, flip: u8) {
            meta.set_property(TIFF, "Orientation", &XmpValue::new(flip.to_string()))
                .unwrap();
        }

        fn write_to_file(xmp_file: &mut XmpFile, meta: &XmpMeta) {
            xmp_file.put_xmp(meta).unwrap();
            xmp_file.close();
        }

        fn write_to_file_try_close(xmp_file: &mut XmpFile, meta: &XmpMeta) {
            xmp_file.put_xmp(meta).unwrap();
            let _ = xmp_file.try_close();
            // This is a race condition: We can't predict which thread
            // will encounter the error on close, so we ignore it.
            // The primary concern here is that we no longer abort the process
            // when that error is encountered.
        }
    }
}
