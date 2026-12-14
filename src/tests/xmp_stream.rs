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

use std::{
    cell::Cell,
    fs::{self, File, OpenOptions},
    io::{self, Cursor, Read, Seek, SeekFrom, Write},
    rc::Rc,
};

use tempfile::tempdir;

use crate::{
    tests::fixtures::*, xmp_ns, OpenFileOptions, UpdatableStream, XmpErrorType, XmpFile, XmpMeta,
    XmpStream,
};

const PSD: &str = "Purple Square.psd";
const JPEG: &str = "image2.jpg";

const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff\
    \x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";

const SVG: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><rect width="1" height="1"/></svg>"#;

fn fixture(name: &str) -> Vec<u8> {
    fs::read(fixture_path(name)).unwrap()
}

fn meta_with_creator_tool(value: &str) -> XmpMeta {
    let mut meta = XmpMeta::new().unwrap();

    meta.set_property(xmp_ns::XMP, "CreatorTool", &value.into())
        .unwrap();

    meta
}

fn creator_tool(content: &[u8]) -> String {
    XmpStream::open_for_read(Cursor::new(content), OpenFileOptions::default())
        .unwrap()
        .xmp()
        .unwrap()
        .unwrap()
        .property(xmp_ns::XMP, "CreatorTool")
        .unwrap()
        .value
}

fn update<S: UpdatableStream>(stream: S, value: &str) {
    let mut s = XmpStream::open_for_update(stream, OpenFileOptions::default()).unwrap();
    let meta = meta_with_creator_tool(value);
    assert!(s.can_put_xmp(&meta));
    s.put_xmp(&meta).unwrap();
    s.close().unwrap();
}

/// What should happen when an operation on a [`TestStream`] is attempted.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum Behavior {
    #[default]
    Normal,
    Fail,
    Panic,
}

impl Behavior {
    fn apply(self, what: &str) -> io::Result<()> {
        match self {
            Self::Normal => Ok(()),
            Self::Fail => Err(io::Error::other(format!("simulated {what} failure"))),
            Self::Panic => panic!("simulated {what} panic"),
        }
    }
}

#[derive(Default)]
struct Controls {
    read: Cell<Behavior>,
    write: Cell<Behavior>,
    seek: Cell<Behavior>,
    set_len: Cell<Behavior>,
    create_temp: Cell<Behavior>,
    flush: Cell<Behavior>,
    flush_count: Cell<usize>,
    temp_count: Cell<usize>,
}

struct TestStream {
    content: Cursor<Vec<u8>>,
    controls: Rc<Controls>,
}

impl TestStream {
    fn new(content: Vec<u8>) -> (Self, Rc<Controls>) {
        let controls = Rc::new(Controls::default());

        let stream = Self {
            content: Cursor::new(content),
            controls: controls.clone(),
        };

        (stream, controls)
    }
}

impl Read for TestStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.controls.read.get().apply("read")?;

        // Verify that short reads are not treated as the end of the stream.
        let len = buf.len().min(1000);
        self.content.read(&mut buf[..len])
    }
}

impl Write for TestStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.controls.write.get().apply("write")?;
        self.content.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.controls.flush.get().apply("flush")?;

        self.controls
            .flush_count
            .set(self.controls.flush_count.get() + 1);

        Ok(())
    }
}

impl Seek for TestStream {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.controls.seek.get().apply("seek")?;
        self.content.seek(pos)
    }
}

impl UpdatableStream for TestStream {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        self.controls.set_len.get().apply("set_len")?;
        self.content.set_len(len)
    }

    fn create_temp(&mut self) -> io::Result<Box<dyn UpdatableStream>> {
        self.controls.create_temp.get().apply("create_temp")?;

        self.controls
            .temp_count
            .set(self.controls.temp_count.get() + 1);

        Ok(Box::new(tempfile::tempfile()?))
    }
}

mod open_for_read {
    use super::*;

    #[test]
    fn borrowed_content() {
        let psd = fixture(PSD);
        assert_eq!(creator_tool(&psd), "Adobe Photoshop CS2 Windows");
    }

    #[test]
    fn ignores_initial_position() {
        let mut psd = Cursor::new(fixture(PSD));
        psd.seek(SeekFrom::End(0)).unwrap();

        let mut s = XmpStream::open_for_read(&mut psd, OpenFileOptions::default()).unwrap();
        assert!(s.xmp().unwrap().is_some());
        s.close().unwrap();
    }

    #[test]
    fn short_reads() {
        let (stream, _) = TestStream::new(fixture(PSD));
        let mut s = XmpStream::open_for_read(stream, OpenFileOptions::default()).unwrap();
        assert!(s.xmp().unwrap().is_some());
    }

    #[test]
    fn no_xmp() {
        let content = fixture("no_xmp.txt");

        let mut s =
            XmpStream::open_for_read(Cursor::new(content), OpenFileOptions::default()).unwrap();

        assert!(s.xmp().unwrap().is_none());
    }

    #[test]
    fn empty() {
        let mut s = XmpStream::open_for_read(Cursor::new(b""), OpenFileOptions::default()).unwrap();

        assert!(s.xmp().unwrap().is_none());
    }

    #[test]
    fn rejects_for_update() {
        let err = XmpStream::open_for_read(
            Cursor::new(fixture(PSD)),
            OpenFileOptions::default().for_update(),
        )
        .err()
        .unwrap();

        assert_eq!(err.error_type, XmpErrorType::BadParam);
    }

    #[test]
    fn no_handler() {
        let err = XmpStream::open_for_read(
            Cursor::new(fixture("no_xmp.txt")),
            OpenFileOptions::default().limited_scanning(),
        )
        .err()
        .unwrap();

        assert_eq!(err.error_type, XmpErrorType::NoFileHandler);
    }

    #[test]
    fn no_smart_handler() {
        let err = XmpStream::open_for_read(
            Cursor::new(fixture("no_xmp.txt")),
            OpenFileOptions::default().use_smart_handler(),
        )
        .err()
        .unwrap();

        assert_eq!(err.error_type, XmpErrorType::NoFileHandler);
        assert!(!err.debug_message.is_empty());
    }

    #[test]
    fn cant_put_xmp() {
        let mut s = XmpStream::open_for_read(Cursor::new(fixture(PSD)), OpenFileOptions::default())
            .unwrap();

        let meta = meta_with_creator_tool("blah");
        assert!(!s.can_put_xmp(&meta));

        let err = s.put_xmp(&meta).unwrap_err();
        assert_eq!(err.error_type, XmpErrorType::BadObject);
        s.close().unwrap();
    }
}

mod open_for_update {
    use super::*;

    /// Verifies that updating a stream has the same result as updating a file.
    fn matches_file(name: &str, content: &[u8], value: &str) -> Vec<u8> {
        let tempdir = tempdir().unwrap();
        let path = tempdir.path().join(name);
        fs::write(&path, content).unwrap();

        let mut f = XmpFile::new().unwrap();

        f.open_file(&path, OpenFileOptions::default().for_update())
            .unwrap();

        f.put_xmp(&meta_with_creator_tool(value)).unwrap();
        f.try_close().unwrap();

        let mut stream = Cursor::new(content.to_vec());
        update(&mut stream, value);

        let content = stream.into_inner();
        assert!(content == fs::read(&path).unwrap());
        assert_eq!(creator_tool(&content), value);
        content
    }

    #[test]
    fn psd() {
        matches_file("test.psd", &fixture(PSD), "blah");
    }

    #[test]
    fn jpeg_grow_and_shrink() {
        let original = fixture(JPEG);
        let large = matches_file("test.jpg", &original, &"x".repeat(50_000));
        assert!(large.len() > original.len() + 50_000);

        let small = matches_file("test.jpg", &large, "blah");
        assert!(small.len() <= large.len());
    }

    #[test]
    fn gif() {
        matches_file("test.gif", GIF, "blah");
    }

    #[test]
    fn svg() {
        matches_file("test.svg", SVG, "blah");
    }

    #[test]
    fn borrowed_vec() {
        let mut content = fixture(JPEG);
        update(Cursor::new(&mut content), &"x".repeat(50_000));
        assert_eq!(creator_tool(&content).len(), 50_000);
    }

    #[test]
    fn boxed() {
        let mut content = Cursor::new(fixture(JPEG));
        let stream: Box<dyn UpdatableStream + '_> = Box::new(&mut content);
        update(stream, &"x".repeat(50_000));
        assert_eq!(creator_tool(content.get_ref()).len(), 50_000);
    }

    #[test]
    fn file() {
        let tempdir = tempdir().unwrap();
        let path = temp_copy_of_fixture(tempdir.path(), JPEG);

        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();

        update(file, &"x".repeat(50_000));
        assert_eq!(creator_tool(&fs::read(&path).unwrap()).len(), 50_000);
    }

    #[test]
    fn custom_temp() {
        let (mut stream, controls) = TestStream::new(fixture(JPEG));
        update(&mut stream, &"x".repeat(50_000));

        assert_eq!(controls.temp_count.get(), 1);
        assert_eq!(controls.flush_count.get(), 1);
        assert_eq!(creator_tool(stream.content.get_ref()).len(), 50_000);
    }

    #[test]
    fn drop_without_close() {
        let original = fixture(JPEG);
        let mut stream = Cursor::new(original.clone());

        {
            let mut s =
                XmpStream::open_for_update(&mut stream, OpenFileOptions::default()).unwrap();

            s.put_xmp(&meta_with_creator_tool("blah")).unwrap();
        }

        assert!(stream.into_inner() == original);
    }

    #[test]
    fn cant_inject_xmp() {
        let mut stream = Cursor::new(fixture("no_xmp.txt"));
        let mut s = XmpStream::open_for_update(&mut stream, OpenFileOptions::default()).unwrap();

        let meta = meta_with_creator_tool("blah");
        assert!(!s.can_put_xmp(&meta));

        let err = s.put_xmp(&meta).unwrap_err();
        assert_eq!(err.error_type, XmpErrorType::Unavailable);
        assert_eq!(err.debug_message, "XMPFiles::PutXMP - Can't inject XMP");
    }
}

mod stream_failure {
    use super::*;

    /// Claims to have read more data than its caller asked for.
    struct OverReportingStream(Cursor<Vec<u8>>);

    impl Read for OverReportingStream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0.read(buf).map(|count| count + 1)
        }
    }

    impl Seek for OverReportingStream {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.0.seek(pos)
        }
    }

    #[test]
    fn read_reports_more_than_requested() {
        for name in [PSD, JPEG, "no_xmp.txt"] {
            let stream = OverReportingStream(Cursor::new(fixture(name)));

            let err = XmpStream::open_for_read(stream, OpenFileOptions::default())
                .err()
                .unwrap();

            assert_eq!(err.error_type, XmpErrorType::ReadError);

            assert_eq!(
                err.debug_message,
                "Stream reported reading more data than was requested"
            );
        }
    }

    /// Reports a length that is less than the amount of data it has, as a file
    /// might if it is growing.
    struct UnderReportedLength(Cursor<Vec<u8>>);

    impl Read for UnderReportedLength {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0.read(buf)
        }
    }

    impl Seek for UnderReportedLength {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            match pos {
                SeekFrom::End(offset) => {
                    let len = self.0.get_ref().len() as u64 / 2;
                    self.0
                        .seek(SeekFrom::Start(len.saturating_add_signed(offset)))
                }

                _ => self.0.seek(pos),
            }
        }
    }

    #[test]
    fn standard_exception_in_cpp() {
        // The packet scanner throws a `std::logic_error` when it is given more
        // data than it expects. The message for that isn't available by the
        // time the error is reported, so a fixed message is used instead.
        let content = b"There is no XMP in this content. ".repeat(100);
        let stream = UnderReportedLength(Cursor::new(content));

        let err = XmpStream::open_for_read(stream, OpenFileOptions::default())
            .err()
            .unwrap();

        assert_eq!(err.error_type, XmpErrorType::StdException);
        assert_eq!(err.debug_message, "C++ standard library exception");
    }

    #[test]
    fn seek_on_open() {
        let (stream, controls) = TestStream::new(fixture(JPEG));
        controls.seek.set(Behavior::Fail);

        let err = XmpStream::open_for_read(stream, OpenFileOptions::default())
            .err()
            .unwrap();

        assert_eq!(err.error_type, XmpErrorType::ExternalFailure);

        assert_eq!(
            err.debug_message,
            "Unable to seek in stream: simulated seek failure"
        );
    }

    #[test]
    fn read_on_open() {
        let (stream, controls) = TestStream::new(fixture(JPEG));
        controls.read.set(Behavior::Fail);

        let err = XmpStream::open_for_read(stream, OpenFileOptions::default())
            .err()
            .unwrap();

        assert_eq!(err.error_type, XmpErrorType::ReadError);

        assert_eq!(
            err.debug_message,
            "Unable to read from stream: simulated read failure"
        );
    }

    #[test]
    #[should_panic(expected = "simulated read panic")]
    fn panic_on_open() {
        let (stream, controls) = TestStream::new(fixture(JPEG));
        controls.read.set(Behavior::Panic);

        let _ = XmpStream::open_for_read(stream, OpenFileOptions::default());
    }

    /// Opens a JPEG and stages an update that requires a temporary stream, then
    /// calls `f` to enable failures before closing the stream.
    fn close_error<F: FnOnce(&Controls)>(f: F) -> (XmpErrorType, String) {
        let (stream, controls) = TestStream::new(fixture(JPEG));
        let mut s = XmpStream::open_for_update(stream, OpenFileOptions::default()).unwrap();

        s.put_xmp(&meta_with_creator_tool(&"x".repeat(50_000)))
            .unwrap();

        f(&controls);

        let err = s.close().unwrap_err();
        (err.error_type, err.debug_message)
    }

    #[test]
    fn read_on_close() {
        assert_eq!(
            close_error(|c| c.read.set(Behavior::Fail)),
            (
                XmpErrorType::ReadError,
                "Unable to read from stream: simulated read failure".to_owned()
            )
        );
    }

    #[test]
    fn write_on_close() {
        assert_eq!(
            close_error(|c| c.write.set(Behavior::Fail)),
            (
                XmpErrorType::WriteError,
                "Unable to write to stream: simulated write failure".to_owned()
            )
        );
    }

    #[test]
    fn set_len_on_close() {
        assert_eq!(
            close_error(|c| c.set_len.set(Behavior::Fail)),
            (
                XmpErrorType::WriteError,
                "Unable to write to stream: simulated set_len failure".to_owned()
            )
        );
    }

    #[test]
    fn create_temp_on_close() {
        assert_eq!(
            close_error(|c| c.create_temp.set(Behavior::Fail)),
            (
                XmpErrorType::WriteError,
                "Unable to write to stream: simulated create_temp failure".to_owned()
            )
        );
    }

    #[test]
    fn flush_on_close() {
        assert_eq!(
            close_error(|c| c.flush.set(Behavior::Fail)),
            (
                XmpErrorType::WriteError,
                "Unable to write to stream: simulated flush failure".to_owned()
            )
        );
    }

    #[test]
    #[should_panic(expected = "simulated write panic")]
    fn panic_on_close() {
        close_error(|c| c.write.set(Behavior::Panic));
    }
}

/// Verifies compliance with the contract for the C++ `XMP_IO` class in cases
/// that the C++ XMP Toolkit doesn't reliably exercise.
mod set_len {
    use super::*;

    #[test]
    fn vec_grows_and_shrinks() {
        let mut stream = Cursor::new(vec![1, 2, 3]);

        stream.set_len(5).unwrap();
        assert_eq!(stream.get_ref(), &[1, 2, 3, 0, 0]);

        stream.set_len(2).unwrap();
        assert_eq!(stream.get_ref(), &[1, 2]);
    }

    #[test]
    fn vec_too_large_to_allocate() {
        let mut stream = Cursor::new(vec![1, 2, 3]);

        for len in [isize::MAX as u64, u64::MAX] {
            let err = stream.set_len(len).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::OutOfMemory);
        }

        assert_eq!(stream.get_ref(), &[1, 2, 3]);
    }

    #[test]
    fn borrowed_vec_too_large_to_allocate() {
        let mut content = vec![1, 2, 3];
        let mut stream = Cursor::new(&mut content);

        let err = stream.set_len(isize::MAX as u64).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::OutOfMemory);
        assert_eq!(content, [1, 2, 3]);
    }
}

mod stream_context {
    use std::ptr;

    use super::*;
    use crate::xmp_stream::{SharedFailures, Stream, StreamContext, StreamError, CALLBACKS};

    const FROM_START: i32 = 0;
    const FROM_CURRENT: i32 = 1;
    const FROM_END: i32 = 2;

    fn read_only(content: &[u8]) -> StreamContext<'_> {
        StreamContext::new(
            Stream::ReadOnly(Box::new(Cursor::new(content))),
            SharedFailures::default(),
        )
        .ok()
        .unwrap()
    }

    fn updatable(content: &mut Vec<u8>) -> StreamContext<'_> {
        StreamContext::new(
            Stream::Updatable(Box::new(Cursor::new(content))),
            SharedFailures::default(),
        )
        .ok()
        .unwrap()
    }

    fn error_type<T>(result: Result<T, StreamError>) -> XmpErrorType {
        result.err().unwrap().error_type
    }

    #[test]
    fn read_past_end() {
        let mut context = read_only(b"abc");
        let mut buffer = [0; 5];

        assert_eq!(context.read(&mut buffer, false).ok(), Some(3));
        assert_eq!(&buffer, b"abc\0\0");

        context.seek(0, FROM_START).ok().unwrap();

        assert_eq!(
            error_type(context.read(&mut buffer, true)),
            XmpErrorType::EnforceFailure
        );
    }

    #[test]
    fn read_only_rejects_changes() {
        let mut context = read_only(b"abc");

        assert_eq!(
            error_type(context.write(b"x")),
            XmpErrorType::FilePermission
        );

        assert_eq!(
            error_type(context.truncate(1)),
            XmpErrorType::FilePermission
        );

        assert_eq!(
            error_type(context.derive_temp()),
            XmpErrorType::FilePermission
        );

        assert_eq!(
            error_type(context.seek(4, FROM_START)),
            XmpErrorType::EnforceFailure
        );
    }

    #[test]
    fn seek() {
        let mut context = read_only(b"abcdef");

        assert_eq!(context.seek(2, FROM_START).ok(), Some(2));
        assert_eq!(context.seek(3, FROM_CURRENT).ok(), Some(5));
        assert_eq!(context.seek(-1, FROM_CURRENT).ok(), Some(4));
        assert_eq!(context.seek(-6, FROM_END).ok(), Some(0));

        assert_eq!(
            error_type(context.seek(-1, FROM_START)),
            XmpErrorType::EnforceFailure
        );

        assert_eq!(error_type(context.seek(0, 3)), XmpErrorType::EnforceFailure);
    }

    #[test]
    fn seek_past_end_extends() {
        let mut content = b"abc".to_vec();
        let mut context = updatable(&mut content);

        assert_eq!(context.seek(2, FROM_END).ok(), Some(5));
        context.write(b"x").ok().unwrap();

        drop(context);
        assert_eq!(content, b"abc\0\0x");
    }

    #[test]
    fn truncate() {
        let mut content = b"abcdef".to_vec();
        let mut context = updatable(&mut content);

        // The position should be unchanged if it is still valid.
        context.seek(2, FROM_START).ok().unwrap();
        context.truncate(4).ok().unwrap();
        assert_eq!(context.seek(0, FROM_CURRENT).ok(), Some(2));

        // Otherwise, it should move to the new end of the stream.
        context.truncate(1).ok().unwrap();
        assert_eq!(context.seek(0, FROM_CURRENT).ok(), Some(1));

        assert_eq!(
            error_type(context.truncate(2)),
            XmpErrorType::EnforceFailure
        );

        assert_eq!(
            error_type(context.truncate(-1)),
            XmpErrorType::EnforceFailure
        );

        drop(context);
        assert_eq!(content, b"a");
    }

    #[test]
    fn absorb_shorter_temp() {
        let mut content = b"abcdef".to_vec();
        let mut context = updatable(&mut content);

        let mut temp = context.derive_temp().ok().unwrap();
        temp.write(b"xyz").ok().unwrap();
        context.absorb_temp(&mut temp).ok().unwrap();
        assert_eq!(context.seek(0, FROM_CURRENT).ok(), Some(0));

        drop(context);
        assert_eq!(content, b"xyz");
    }

    #[test]
    fn absorb_incomplete_temp() {
        let mut content = b"abcdef".to_vec();
        let mut context = updatable(&mut content);

        // Simulate a temporary stream that loses some of its content.
        let mut temp_content = tempfile::tempfile().unwrap();
        temp_content.write_all(b"xyz").unwrap();

        let mut temp = StreamContext::new(
            Stream::Updatable(Box::new(temp_content.try_clone().unwrap())),
            SharedFailures::default(),
        )
        .ok()
        .unwrap();

        temp_content.set_len(1).unwrap();

        assert_eq!(
            error_type(context.absorb_temp(&mut temp)),
            XmpErrorType::EnforceFailure
        );
    }

    #[test]
    fn null_buffer_if_count_is_zero() {
        let mut content = b"abc".to_vec();
        let context = Box::into_raw(Box::new(updatable(&mut content))).cast();
        let mut count = 42;

        // SAFETY: `context` is valid until it is released by `CALLBACKS.drop`.
        unsafe {
            assert_eq!(
                (CALLBACKS.read)(context, ptr::null_mut(), 0, true, &mut count),
                0
            );

            assert_eq!((CALLBACKS.write)(context, ptr::null(), 0), 0);
            (CALLBACKS.drop)(context);
        }

        assert_eq!(count, 0);
        assert_eq!(content, b"abc");
    }

    #[test]
    fn panic_on_drop_does_not_abort() {
        struct PanicOnDrop(Cursor<Vec<u8>>);

        impl Read for PanicOnDrop {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0.read(buf)
            }
        }

        impl Seek for PanicOnDrop {
            fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
                self.0.seek(pos)
            }
        }

        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                panic!("simulated drop panic");
            }
        }

        let stream = PanicOnDrop(Cursor::new(fixture(PSD)));
        let mut s = XmpStream::open_for_read(stream, OpenFileOptions::default()).unwrap();
        assert!(s.xmp().unwrap().is_some());
        drop(s);
    }
}
