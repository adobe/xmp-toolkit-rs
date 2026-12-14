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
    any::Any,
    cell::RefCell,
    ffi::{c_char, c_void, CStr},
    fs::File,
    io::{self, Cursor, Read, Seek, SeekFrom, Write},
    marker::PhantomData,
    panic::{catch_unwind, resume_unwind, AssertUnwindSafe},
    ptr,
    rc::Rc,
    slice,
};

use crate::{ffi, OpenFileOptions, XmpError, XmpErrorType, XmpFile, XmpMeta, XmpResult};

/// Provides access to the main (document-level) metadata in a Rust stream.
///
/// This is the equivalent of [`XmpFile`] for content that isn't (or isn't
/// directly) a file on disk, such as an in-memory buffer. The C++ XMP Toolkit
/// refers to this feature as "client-managed I/O."
///
/// The file format is determined solely by inspecting the content of the
/// stream, since there is no file name. Formats that are recognized by file
/// name or folder structure, or which store XMP in a separate sidecar file
/// (MPEG-2, for example), are not supported.
///
/// # Reading metadata
///
/// ```
/// use std::io::Cursor;
///
/// use xmp_toolkit::{OpenFileOptions, XmpMeta, XmpResult, XmpStream};
///
/// fn read_xmp(image: &[u8]) -> XmpResult<Option<XmpMeta>> {
///     let mut stream = XmpStream::open_for_read(Cursor::new(image), OpenFileOptions::default())?;
///     stream.xmp()
/// }
/// ```
///
/// # Updating metadata
///
/// Pass a mutable reference to the stream if you need access to its content
/// after it has been updated.
///
/// ```
/// use std::io::Cursor;
///
/// use xmp_toolkit::{xmp_ns, OpenFileOptions, XmpMeta, XmpResult, XmpStream};
///
/// fn set_creator_tool(image: Vec<u8>) -> XmpResult<Vec<u8>> {
///     let mut image = Cursor::new(image);
///
///     let mut stream = XmpStream::open_for_update(&mut image, OpenFileOptions::default())?;
///
///     let mut meta = match stream.xmp()? {
///         Some(meta) => meta,
///         None => XmpMeta::new()?,
///     };
///
///     meta.set_property(xmp_ns::XMP, "CreatorTool", &"my tool".into())?;
///     stream.put_xmp(&meta)?;
///     stream.close()?;
///
///     Ok(image.into_inner())
/// }
/// ```
pub struct XmpStream<'a> {
    /// The C++ object behind this owns the [`StreamContext`].
    file: XmpFile,

    /// Failures reported by the [`StreamContext`].
    failures: SharedFailures,

    phantom: PhantomData<StreamContext<'a>>,
}

impl<'a> XmpStream<'a> {
    /// Opens a stream for read-only access to its metadata.
    ///
    /// The entire content of the stream is considered, regardless of its
    /// current position. The position of the stream is unspecified after this
    /// call.
    ///
    /// ## Arguments
    ///
    /// * `stream`: The stream to be read. This may be a mutable reference to a
    ///   stream.
    ///
    /// * `options`: A set of option flags that describe the desired access. An
    ///   error of type [`XmpErrorType::BadParam`] is returned if this includes
    ///   [`OpenFileOptions::for_update`].
    pub fn open_for_read<S: Read + Seek + 'a>(
        stream: S,
        options: OpenFileOptions,
    ) -> XmpResult<Self> {
        if options.options & OpenFileOptions::default().for_update().options != 0 {
            return Err(XmpError {
                error_type: XmpErrorType::BadParam,
                debug_message: "Use XmpStream::open_for_update to update a stream".to_owned(),
            });
        }

        Self::open(Stream::ReadOnly(Box::new(stream)), options.for_read())
    }

    /// Opens a stream for reading and writing its metadata.
    ///
    /// The entire content of the stream is considered, regardless of its
    /// current position. The position of the stream is unspecified after this
    /// call.
    ///
    /// The content of the stream is not changed until [`XmpStream::close`] is
    /// called.
    ///
    /// ## Arguments
    ///
    /// * `stream`: The stream to be updated. This will typically be a mutable
    ///   reference to a stream so that its content can be accessed afterward.
    ///
    /// * `options`: A set of option flags that describe the desired access. It
    ///   is not necessary to include [`OpenFileOptions::for_update`].
    pub fn open_for_update<S: UpdatableStream + 'a>(
        stream: S,
        options: OpenFileOptions,
    ) -> XmpResult<Self> {
        Self::open(Stream::Updatable(Box::new(stream)), options.for_update())
    }

    fn open(stream: Stream<'a>, options: OpenFileOptions) -> XmpResult<Self> {
        let failures = SharedFailures::default();

        let context =
            StreamContext::new(stream, failures.clone()).map_err(|err| err.into_xmp_error())?;

        let result = Self {
            file: XmpFile::new()?,
            failures,
            phantom: PhantomData,
        };

        let mut err = ffi::CXmpError::default();

        // SAFETY: This call transfers ownership of the context to the C++
        // object, which will release it via the `drop` callback when
        // `result.file` is dropped. The `phantom` member ensures that happens
        // before `'a` ends.
        unsafe {
            ffi::CXmpFileOpenStream(
                result.file.f,
                &mut err,
                &CALLBACKS,
                Box::into_raw(Box::new(context)).cast(),
                options.options,
            );
        }

        result.check(XmpError::raise_from_c(&err))?;
        Ok(result)
    }

    /// Retrieves the XMP metadata from the stream.
    ///
    /// If no XMP is present, will return `Ok(None)`.
    pub fn xmp(&mut self) -> XmpResult<Option<XmpMeta>> {
        let result = self.file.try_xmp();
        self.check(result)
    }

    /// Reports whether this stream can be updated with a specific XMP packet.
    ///
    /// This is equivalent to [`XmpFile::can_put_xmp`].
    pub fn can_put_xmp(&self, meta: &XmpMeta) -> bool {
        let result = self.file.can_put_xmp(meta);
        self.check(Ok(result)).unwrap_or_default()
    }

    /// Updates the XMP metadata in this object without writing to the stream.
    ///
    /// The stream is not written until [`XmpStream::close`] is called.
    pub fn put_xmp(&mut self, meta: &XmpMeta) -> XmpResult<()> {
        let result = self.file.put_xmp(meta);
        self.check(result)
    }

    /// Writes any necessary output to the stream and stops using it.
    ///
    /// If this struct is dropped without calling this function, any pending
    /// updates are lost.
    ///
    /// Updates are not atomic. If this function returns an error, the stream
    /// may have been partially updated.
    pub fn close(mut self) -> XmpResult<()> {
        let result = self.file.try_close();
        self.check(result)
    }

    /// Finishes a call to the C++ XMP Toolkit.
    ///
    /// Resumes any panic that occurred in a callback and adds detail to the
    /// error if it was caused by a callback.
    fn check<T>(&self, result: XmpResult<T>) -> XmpResult<T> {
        let failures = self.failures.take();

        if let Some(panic) = failures.panic {
            resume_unwind(panic);
        }

        // The C++ XMP Toolkit will ignore some failures, so it's important to
        // verify that this error is actually a result of the failure.
        result.map_err(|mut err| {
            if let Some(message) = failures.message {
                if err.debug_message.as_bytes() == ERROR_MESSAGE.to_bytes() {
                    err.debug_message = message;
                }
            }

            err
        })
    }
}

/// A stream that can be updated by [`XmpStream::open_for_update`].
///
/// This is implemented for [`File`] and for [`Cursor`]s that contain a
/// [`Vec<u8>`]. To support another type of storage, implement this trait for
/// it.
pub trait UpdatableStream: Read + Write + Seek {
    /// Truncates or extends this stream to the specified length in bytes.
    ///
    /// If the stream is extended, the content of the added portion should be
    /// zeros. The stream's position after this call is unspecified.
    fn set_len(&mut self, len: u64) -> io::Result<()>;

    /// Creates an empty stream for temporary storage.
    ///
    /// For many file formats, if the new metadata doesn't fit in the space
    /// occupied by the existing metadata, the entire content will be written
    /// to a temporary stream, then copied back to the original stream. The
    /// temporary stream is dropped when it is no longer needed.
    ///
    /// The default implementation creates an in-memory buffer. Consider
    /// overriding this if your content might be too large for that.
    fn create_temp(&mut self) -> io::Result<Box<dyn UpdatableStream>> {
        Ok(Box::new(Cursor::new(Vec::new())))
    }
}

impl UpdatableStream for File {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        File::set_len(self, len)
    }
}

impl UpdatableStream for Cursor<Vec<u8>> {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        set_vec_len(self.get_mut(), len)
    }
}

impl UpdatableStream for Cursor<&mut Vec<u8>> {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        set_vec_len(self.get_mut(), len)
    }
}

impl<S: UpdatableStream + ?Sized> UpdatableStream for &mut S {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        (**self).set_len(len)
    }

    fn create_temp(&mut self) -> io::Result<Box<dyn UpdatableStream>> {
        (**self).create_temp()
    }
}

impl<S: UpdatableStream + ?Sized> UpdatableStream for Box<S> {
    fn set_len(&mut self, len: u64) -> io::Result<()> {
        (**self).set_len(len)
    }

    fn create_temp(&mut self) -> io::Result<Box<dyn UpdatableStream>> {
        (**self).create_temp()
    }
}

fn set_vec_len(vec: &mut Vec<u8>, len: u64) -> io::Result<()> {
    let len = usize::try_from(len).map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;

    // The length can come from the content of the stream. `Vec::resize` would
    // abort the process if there isn't enough memory for it.
    vec.try_reserve(len.saturating_sub(vec.len()))
        .map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;

    vec.resize(len, 0);
    Ok(())
}

pub(crate) trait ReadSeek: Read + Seek {}

impl<S: Read + Seek> ReadSeek for S {}

pub(crate) enum Stream<'a> {
    ReadOnly(Box<dyn ReadSeek + 'a>),
    Updatable(Box<dyn UpdatableStream + 'a>),
}

impl<'a> Stream<'a> {
    fn updatable(&mut self) -> Result<&mut (dyn UpdatableStream + 'a), StreamError> {
        match self {
            Self::ReadOnly(_) => Err(StreamError {
                error_type: XmpErrorType::FilePermission,
                message: "Stream is read-only".to_owned(),
            }),

            Self::Updatable(stream) => Ok(stream.as_mut()),
        }
    }
}

impl Read for Stream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::ReadOnly(stream) => stream.read(buf),
            Self::Updatable(stream) => stream.read(buf),
        }
    }
}

impl Seek for Stream<'_> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            Self::ReadOnly(stream) => stream.seek(pos),
            Self::Updatable(stream) => stream.seek(pos),
        }
    }
}

/// Describes why a callback failed.
pub(crate) struct StreamError {
    pub(crate) error_type: XmpErrorType,
    pub(crate) message: String,
}

impl StreamError {
    fn read(err: io::Error) -> Self {
        Self {
            error_type: XmpErrorType::ReadError,
            message: format!("Unable to read from stream: {err}"),
        }
    }

    fn write(err: io::Error) -> Self {
        Self {
            error_type: XmpErrorType::WriteError,
            message: format!("Unable to write to stream: {err}"),
        }
    }

    fn seek(err: io::Error) -> Self {
        Self {
            error_type: XmpErrorType::ExternalFailure,
            message: format!("Unable to seek in stream: {err}"),
        }
    }

    fn enforce(message: &str) -> Self {
        Self {
            error_type: XmpErrorType::EnforceFailure,
            message: message.to_owned(),
        }
    }

    fn into_xmp_error(self) -> XmpError {
        XmpError {
            error_type: self.error_type,
            debug_message: self.message,
        }
    }
}

/// Failures that have occurred since the current call to the C++ XMP Toolkit
/// began.
#[derive(Default)]
pub(crate) struct Failures {
    message: Option<String>,
    panic: Option<Box<dyn Any + Send>>,
}

pub(crate) type SharedFailures = Rc<RefCell<Failures>>;

/// Implements the behavior that the C++ XMP Toolkit's `XMP_IO` class requires
/// on top of a Rust stream.
pub(crate) struct StreamContext<'a> {
    stream: Stream<'a>,
    position: u64,

    /// The C++ XMP Toolkit requests this often and there is no inexpensive way
    /// to ask a stream for its length.
    len: u64,

    failures: SharedFailures,
}

impl<'a> StreamContext<'a> {
    pub(crate) fn new(
        mut stream: Stream<'a>,
        failures: SharedFailures,
    ) -> Result<Self, StreamError> {
        let len = stream.seek(SeekFrom::End(0)).map_err(StreamError::seek)?;
        stream.rewind().map_err(StreamError::seek)?;

        Ok(Self {
            stream,
            position: 0,
            len,
            failures,
        })
    }

    pub(crate) fn read(&mut self, buffer: &mut [u8], read_all: bool) -> Result<usize, StreamError> {
        let mut count = 0;

        while count < buffer.len() {
            match self.stream.read(&mut buffer[count..]) {
                Ok(0) => break,

                // `Read` is safe to implement, so a stream can't be trusted to
                // honor the size of the buffer. C++ code relies on this count
                // to decide how much of its buffer is valid.
                Ok(n) if n > buffer.len() - count => {
                    return Err(StreamError {
                        error_type: XmpErrorType::ReadError,
                        message: "Stream reported reading more data than was requested".to_owned(),
                    });
                }

                Ok(n) => count += n,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => (),
                Err(err) => return Err(StreamError::read(err)),
            }
        }

        self.position += count as u64;

        if read_all && count < buffer.len() {
            return Err(StreamError::enforce("Not enough data in stream"));
        }

        Ok(count)
    }

    pub(crate) fn write(&mut self, buffer: &[u8]) -> Result<(), StreamError> {
        self.stream
            .updatable()?
            .write_all(buffer)
            .map_err(StreamError::write)?;

        self.position += buffer.len() as u64;
        self.len = self.len.max(self.position);
        Ok(())
    }

    pub(crate) fn seek(&mut self, offset: i64, mode: i32) -> Result<u64, StreamError> {
        // These match the values of the `SeekMode` enum in C++.
        let base = match mode {
            0 => 0,
            1 => self.position,
            2 => self.len,
            _ => return Err(StreamError::enforce("Invalid seek mode")),
        };

        let position = base
            .checked_add_signed(offset)
            .ok_or_else(|| StreamError::enforce("Seek before start of stream"))?;

        if position > self.len {
            if matches!(self.stream, Stream::ReadOnly(_)) {
                return Err(StreamError::enforce("Seek beyond end of read-only stream"));
            }

            self.set_len(position)?;
        }

        self.seek_to(position)?;
        Ok(position)
    }

    pub(crate) fn truncate(&mut self, len: i64) -> Result<(), StreamError> {
        let len = u64::try_from(len)
            .ok()
            .filter(|len| *len <= self.len)
            .ok_or_else(|| StreamError::enforce("Invalid length for truncate"))?;

        self.set_len(len)?;
        self.seek_to(self.position.min(len))
    }

    fn flush(&mut self) -> Result<(), StreamError> {
        match &mut self.stream {
            Stream::ReadOnly(_) => Ok(()),
            Stream::Updatable(stream) => stream.flush().map_err(StreamError::write),
        }
    }

    pub(crate) fn derive_temp(&mut self) -> Result<StreamContext<'static>, StreamError> {
        let temp = self
            .stream
            .updatable()?
            .create_temp()
            .map_err(StreamError::write)?;

        StreamContext::new(Stream::Updatable(temp), self.failures.clone())
    }

    pub(crate) fn absorb_temp(&mut self, temp: &mut StreamContext) -> Result<(), StreamError> {
        temp.seek_to(0)?;
        self.seek_to(0)?;

        let mut buffer = vec![0; 64 * 1024];

        loop {
            let count = temp.read(&mut buffer, false)?;
            if count == 0 {
                break;
            }

            self.write(&buffer[..count])?;
        }

        if self.position != temp.len {
            return Err(StreamError::enforce("Temporary stream was truncated"));
        }

        self.set_len(temp.len)?;
        self.seek_to(0)
    }

    fn set_len(&mut self, len: u64) -> Result<(), StreamError> {
        self.stream
            .updatable()?
            .set_len(len)
            .map_err(StreamError::write)?;

        self.len = len;
        Ok(())
    }

    fn seek_to(&mut self, position: u64) -> Result<(), StreamError> {
        self.stream
            .seek(SeekFrom::Start(position))
            .map_err(StreamError::seek)?;

        self.position = position;
        Ok(())
    }
}

/// Message used by C++ code to report that a callback failed.
const ERROR_MESSAGE: &CStr = c"Client-managed stream failure";

pub(crate) const CALLBACKS: ffi::CXmpStreamCallbacks = ffi::CXmpStreamCallbacks {
    read: stream_read,
    write: stream_write,
    seek: stream_seek,
    length: stream_length,
    truncate: stream_truncate,
    flush: stream_flush,
    derive_temp: stream_derive_temp,
    absorb_temp: stream_absorb_temp,
    drop: stream_drop,
    error_message: ERROR_MESSAGE.as_ptr() as *const c_char,
};

/// Calls `f` with the [`StreamContext`] described by `context`.
///
/// Returns 0 on success or an XMP error code on failure. Captures any panic,
/// since it's not possible to unwind through C++ code.
///
/// # Safety
///
/// `context` must point to a valid [`StreamContext`] that is not accessed by
/// any other means for the duration of this call.
unsafe fn with_context<F>(context: *mut c_void, f: F) -> i32
where
    F: FnOnce(&mut StreamContext) -> Result<(), StreamError>,
{
    // SAFETY: Guaranteed by the caller.
    let context = unsafe { &mut *context.cast::<StreamContext>() };
    let result = catch_unwind(AssertUnwindSafe(|| f(context)));
    let mut failures = context.failures.borrow_mut();

    match result {
        Ok(Ok(())) => 0,

        Ok(Err(err)) => {
            failures.message = Some(err.message);
            err.error_type as i32
        }

        Err(panic) => {
            failures.panic = Some(panic);
            XmpErrorType::ExternalFailure as i32
        }
    }
}

// SAFETY: For all of the following functions, `context` must meet the
// requirements of `with_context`, `buffer` must be valid for `count` bytes, and
// each `out_*` parameter must be valid for writes. These are all guaranteed by
// the `RustStreamIO` class in `ffi.cpp` and by the contract for `XMP_IO`.

unsafe extern "C" fn stream_read(
    context: *mut c_void,
    buffer: *mut u8,
    count: u32,
    read_all: bool,
    out_count: *mut u32,
) -> i32 {
    with_context(context, |context| {
        if count == 0 {
            *out_count = 0;
            return Ok(());
        }

        // C++ will often provide an uninitialized buffer. It's not valid to
        // create a slice from that, so initialize it first.
        ptr::write_bytes(buffer, 0, count as usize);
        let buffer = slice::from_raw_parts_mut(buffer, count as usize);

        *out_count = context.read(buffer, read_all)? as u32;
        Ok(())
    })
}

unsafe extern "C" fn stream_write(context: *mut c_void, buffer: *const u8, count: u32) -> i32 {
    with_context(context, |context| {
        if count == 0 {
            return Ok(());
        }

        context.write(slice::from_raw_parts(buffer, count as usize))
    })
}

unsafe extern "C" fn stream_seek(
    context: *mut c_void,
    offset: i64,
    mode: i32,
    out_position: *mut i64,
) -> i32 {
    with_context(context, |context| {
        *out_position = context.seek(offset, mode)? as i64;
        Ok(())
    })
}

unsafe extern "C" fn stream_length(context: *mut c_void, out_length: *mut i64) -> i32 {
    with_context(context, |context| {
        *out_length = context.len as i64;
        Ok(())
    })
}

unsafe extern "C" fn stream_truncate(context: *mut c_void, length: i64) -> i32 {
    with_context(context, |context| context.truncate(length))
}

unsafe extern "C" fn stream_flush(context: *mut c_void) -> i32 {
    with_context(context, |context| context.flush())
}

unsafe extern "C" fn stream_derive_temp(context: *mut c_void, out_temp: *mut *mut c_void) -> i32 {
    with_context(context, |context| {
        let temp = context.derive_temp()?;
        *out_temp = Box::into_raw(Box::new(temp)).cast();
        Ok(())
    })
}

unsafe extern "C" fn stream_absorb_temp(context: *mut c_void, temp: *mut c_void) -> i32 {
    with_context(context, |context| {
        // SAFETY: The temporary stream always has its own context.
        context.absorb_temp(&mut *temp.cast::<StreamContext>())
    })
}

unsafe extern "C" fn stream_drop(context: *mut c_void) {
    let context = Box::from_raw(context.cast::<StreamContext>());
    let failures = context.failures.clone();

    if let Err(panic) = catch_unwind(AssertUnwindSafe(|| drop(context))) {
        failures.borrow_mut().panic = Some(panic);
    }
}
