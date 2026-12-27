#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use win::*;

#[cfg(unix)]
mod unix {
    use crate::{Connection, Stream, framed};
    use std::fs;
    use std::io;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use tokio::net::{UnixListener, UnixStream};

    pub fn data_dir() -> PathBuf {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        if cfg!(target_os = "macos") {
            home.join("Library/Application Support/OverlayKit")
        } else {
            home.join(".local/share/overlaykit")
        }
    }

    pub struct Listener(UnixListener);

    impl Listener {
        pub fn bind() -> io::Result<Self> {
            let dir = data_dir();
            fs::create_dir_all(&dir)?;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
            let path = dir.join("overlaykit.sock");
            if std::os::unix::net::UnixStream::connect(&path).is_ok() {
                return Err(io::ErrorKind::AddrInUse.into());
            }
            let _ = fs::remove_file(&path);
            let listener = UnixListener::bind(&path)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
            Ok(Self(listener))
        }

        pub async fn accept(&mut self) -> io::Result<Connection> {
            Ok(framed(Box::new(self.0.accept().await?.0)))
        }
    }

    pub async fn connect() -> io::Result<Box<dyn Stream>> {
        Ok(Box::new(UnixStream::connect(data_dir().join("overlaykit.sock")).await?))
    }
}

#[cfg(windows)]
mod win {
    use crate::{Connection, Stream, framed};
    use std::ffi::c_void;
    use std::io;
    use std::path::PathBuf;
    use std::time::Duration;
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions};
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows::Win32::Security::{GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    use windows::core::{HSTRING, PWSTR};

    const PIPE_BUSY: i32 = 231;

    pub fn data_dir() -> PathBuf {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("OverlayKit")
    }

    fn user_sid() -> io::Result<String> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
            let mut buffer = [0u64; 64];
            let mut used = 0;
            let result = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut used);
            let _ = CloseHandle(token);
            result?;
            let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
            let mut text = PWSTR::null();
            ConvertSidToStringSidW(user.User.Sid, &mut text)?;
            let sid = text.to_string().map_err(io::Error::other);
            LocalFree(Some(HLOCAL(text.0.cast())));
            sid
        }
    }

    pub struct Listener {
        name: String,
        sddl: HSTRING,
        next: NamedPipeServer,
    }

    fn create(name: &str, sddl: &HSTRING, first: bool) -> io::Result<NamedPipeServer> {
        unsafe {
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, SDDL_REVISION_1, &mut descriptor, None)?;
            let mut attributes = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor.0,
                bInheritHandle: false.into(),
            };
            let server = ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(name, (&raw mut attributes).cast::<c_void>());
            LocalFree(Some(HLOCAL(descriptor.0)));
            server
        }
    }

    impl Listener {
        pub fn bind() -> io::Result<Self> {
            let sid = user_sid()?;
            let name = format!(r"\\.\pipe\overlaykit-{sid}");
            let sddl = HSTRING::from(format!("D:P(A;;GA;;;{sid})"));
            let next = create(&name, &sddl, true)?;
            Ok(Self { name, sddl, next })
        }

        pub async fn accept(&mut self) -> io::Result<Connection> {
            self.next.connect().await?;
            let connected = std::mem::replace(&mut self.next, create(&self.name, &self.sddl, false)?);
            Ok(framed(Box::new(connected)))
        }
    }

    pub async fn connect() -> io::Result<Box<dyn Stream>> {
        let name = format!(r"\\.\pipe\overlaykit-{}", user_sid()?);
        for _ in 0..40 {
            match ClientOptions::new().open(&name) {
                Err(e) if e.raw_os_error() == Some(PIPE_BUSY) => tokio::time::sleep(Duration::from_millis(25)).await,
                other => return Ok(Box::new(other?)),
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}
