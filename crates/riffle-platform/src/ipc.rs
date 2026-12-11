//! Local IPC (15 D6, REQ-PLT-03): a Unix domain socket, mode 0600 in a 0700 directory, whose
//! accepted peers are checked with `getpeereid` against the server's own uid. Windows uses a
//! named pipe with a current-user DACL (`windows.rs`).

use std::path::{Path, PathBuf};

/// `sizeof(sun_path)` on macOS, terminator included (D6).
pub const SUN_PATH_MAX: usize = 104;

/// Picks the MCP socket path (D6): `<support>/mcp.sock`, or `<user temp>/riffle/mcp.sock`
/// when that does not fit in `sun_path`. Never truncates: if neither fits it returns the
/// error that Settings → Agents & MCP shows.
pub fn choose_socket_path(app_support: &Path, user_temp: &Path) -> crate::Result<PathBuf> {
    let primary = app_support.join("mcp.sock");
    if fits(&primary) {
        return Ok(primary);
    }
    let fallback = user_temp.join("riffle").join("mcp.sock");
    if fits(&fallback) {
        return Ok(fallback);
    }
    Err(crate::PlatformError::SocketPathTooLong(primary))
}

fn fits(p: &Path) -> bool {
    p.as_os_str().len() < SUN_PATH_MAX
}

#[cfg(any(target_os = "macos", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
pub mod unix {
    use std::io::{self, Read, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};

    use crate::{IpcListener, IpcStream, PlatformError, Result};

    /// The uid of the process at the other end of `stream`.
    pub fn peer_uid(stream: &UnixStream) -> io::Result<u32> {
        let mut uid: libc::uid_t = 0;
        let mut gid: libc::gid_t = 0;
        // SAFETY: valid fd, valid out-pointers.
        let rc = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(uid)
    }

    pub struct UnixIpcStream {
        stream: UnixStream,
        uid: u32,
    }

    impl Read for UnixIpcStream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.stream.read(buf)
        }
    }

    impl Write for UnixIpcStream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.stream.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.stream.flush()
        }
    }

    impl IpcStream for UnixIpcStream {
        fn peer_uid(&self) -> u32 {
            self.uid
        }
        fn set_read_timeout(&self, timeout: Option<std::time::Duration>) -> io::Result<()> {
            self.stream.set_read_timeout(timeout)
        }
    }

    pub struct UnixIpcListener {
        listener: UnixListener,
        path: PathBuf,
        expected_uid: u32,
    }

    impl UnixIpcListener {
        /// Binds at `path`: creates the parent directory `0700`, removes a stale socket, and
        /// sets the socket `0600`.
        pub fn bind(path: &Path) -> Result<Self> {
            // SAFETY: geteuid cannot fail.
            Self::bind_for_uid(path, unsafe { libc::geteuid() })
        }

        /// Binds, accepting only peers whose uid is `expected_uid` (tests use another uid to
        /// exercise rejection).
        pub fn bind_for_uid(path: &Path, expected_uid: u32) -> Result<Self> {
            if path.as_os_str().len() >= super::SUN_PATH_MAX {
                return Err(PlatformError::SocketPathTooLong(path.to_path_buf()));
            }
            if let Some(dir) = path.parent() {
                std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
                std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
            }
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            let listener = UnixListener::bind(path)?;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
            Ok(UnixIpcListener { listener, path: path.to_path_buf(), expected_uid })
        }
    }

    impl IpcListener for UnixIpcListener {
        fn accept(&self) -> Result<Box<dyn IpcStream>> {
            let (stream, _) = self.listener.accept()?;
            let uid = peer_uid(&stream)?;
            if uid != self.expected_uid {
                let _ = stream.shutdown(std::net::Shutdown::Both);
                return Err(PlatformError::PeerRejected { uid });
            }
            Ok(Box::new(UnixIpcStream { stream, uid }))
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for UnixIpcListener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    pub fn connect(path: &Path) -> Result<Box<dyn IpcStream>> {
        let stream = UnixStream::connect(path)?;
        let uid = peer_uid(&stream)?;
        Ok(Box::new(UnixIpcStream { stream, uid }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::IpcListener as _;

    #[test]
    fn plt_03_socket_path_falls_back_when_too_long() {
        let short = Path::new("/Users/p/Library/Application Support/Riffle");
        assert_eq!(choose_socket_path(short, Path::new("/tmp/u")).unwrap(), short.join("mcp.sock"));
        let long = PathBuf::from(format!("/Users/{}/Library/Application Support/Riffle", "x".repeat(60)));
        assert_eq!(
            choose_socket_path(&long, Path::new("/var/folders/ab/T")).unwrap(),
            PathBuf::from("/var/folders/ab/T/riffle/mcp.sock")
        );
        assert!(choose_socket_path(&long, &long).is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn plt_03_unix_socket_is_0600_and_checks_peer_uid() {
        use std::io::{Read, Write};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::Builder::new().prefix("rp").tempdir_in(if cfg!(windows) { std::env::temp_dir() } else { "/tmp".into() }).unwrap();
        let path = dir.path().join("s").join("mcp.sock");
        let listener = unix::UnixIpcListener::bind(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dmode = std::fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dmode, 0o700);

        let p2 = path.clone();
        let client = std::thread::spawn(move || {
            let mut c = unix::connect(&p2).unwrap();
            c.write_all(b"ping").unwrap();
            let mut buf = [0u8; 4];
            c.read_exact(&mut buf).unwrap();
            buf
        });
        let mut server = listener.accept().unwrap();
        assert_eq!(server.peer_uid(), unsafe { libc::geteuid() });
        let mut buf = [0u8; 4];
        server.read_exact(&mut buf).unwrap();
        server.write_all(b"pong").unwrap();
        assert_eq!(&client.join().unwrap(), b"pong");
        assert_eq!(&buf, b"ping");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn plt_03_unix_socket_rejects_peer_of_another_user() {
        let dir = tempfile::Builder::new().prefix("rp").tempdir_in(if cfg!(windows) { std::env::temp_dir() } else { "/tmp".into() }).unwrap();
        let path = dir.path().join("mcp.sock");
        let me = unsafe { libc::geteuid() };
        let listener = unix::UnixIpcListener::bind_for_uid(&path, me + 1).unwrap();
        let p2 = path.clone();
        let t = std::thread::spawn(move || unix::connect(&p2).map(|_| ()));
        match listener.accept() {
            Err(crate::PlatformError::PeerRejected { uid }) => assert_eq!(uid, me),
            other => panic!("expected rejection, got {:?}", other.map(|_| ())),
        }
        let _ = t.join();
    }
}
