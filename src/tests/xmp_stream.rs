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
