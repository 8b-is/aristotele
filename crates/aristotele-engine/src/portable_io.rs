//! OS-agnostic positional `ReadAt` adapter for `kolibry-gguf` across Unix, Windows, and fallback targets.

use kolibry_gguf::{GgufError, ReadAt};
use std::fs::File;
use std::path::Path;

#[cfg(not(any(unix, windows)))]
use std::io::{Read, Seek, SeekFrom};
#[cfg(not(any(unix, windows)))]
use std::sync::Mutex;

/// Cross-platform positional file reader implementing `kolibry_gguf::ReadAt`.
pub struct PortableFileReader {
    #[cfg(any(unix, windows))]
    file: File,
    #[cfg(not(any(unix, windows)))]
    file: Mutex<File>,
    len: u64,
}

impl PortableFileReader {
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Self {
            #[cfg(any(unix, windows))]
            file,
            #[cfg(not(any(unix, windows)))]
            file: Mutex::new(file),
            len,
        })
    }
}

impl ReadAt for PortableFileReader {
    #[inline]
    fn file_len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, dst: &mut [u8]) -> Result<(), GgufError> {
        let end = offset
            .checked_add(dst.len() as u64)
            .ok_or(GgufError::OutOfBounds)?;
        if end > self.len {
            return Err(GgufError::OutOfBounds);
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            let mut filled = 0usize;
            while filled < dst.len() {
                let n = self
                    .file
                    .read_at(&mut dst[filled..], offset + filled as u64)
                    .map_err(|_| GgufError::OutOfBounds)?;
                if n == 0 {
                    return Err(GgufError::OutOfBounds);
                }
                filled += n;
            }
            Ok(())
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let mut filled = 0usize;
            while filled < dst.len() {
                let n = self
                    .file
                    .seek_read(&mut dst[filled..], offset + filled as u64)
                    .map_err(|_| GgufError::OutOfBounds)?;
                if n == 0 {
                    return Err(GgufError::OutOfBounds);
                }
                filled += n;
            }
            Ok(())
        }

        #[cfg(not(any(unix, windows)))]
        {
            let mut guard = self.file.lock().map_err(|_| GgufError::OutOfBounds)?;
            guard
                .seek(SeekFrom::Start(offset))
                .map_err(|_| GgufError::OutOfBounds)?;
            guard.read_exact(dst).map_err(|_| GgufError::OutOfBounds)?;
            Ok(())
        }
    }
}
