//! Where the speech process listens: a Unix socket on the same machine, or TCP
//! for a speech process elsewhere in the LAN.

use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream, UnixListener, UnixStream};

/// The reading side of a connection.
pub type ReadHalf = Box<dyn AsyncRead + Send + Unpin>;
/// The writing side of a connection.
pub type WriteHalf = Box<dyn AsyncWrite + Send + Unpin>;

/// A socket address of the speech process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    /// A Unix socket path.
    Unix(PathBuf),
    /// A TCP address. The stream is not encrypted: keep it inside a trusted LAN.
    Tcp(SocketAddr),
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unix(path) => write!(f, "unix:{}", path.display()),
            Self::Tcp(addr) => write!(f, "tcp:{addr}"),
        }
    }
}

impl Endpoint {
    /// Connects and splits the connection into its two halves.
    pub async fn connect(&self) -> std::io::Result<(ReadHalf, WriteHalf)> {
        match self {
            Self::Unix(path) => {
                let (r, w) = UnixStream::connect(path).await?.into_split();
                Ok((Box::new(r), Box::new(w)))
            }
            Self::Tcp(addr) => {
                let stream = TcpStream::connect(addr).await?;
                // Audio frames are small and latency-bound.
                stream.set_nodelay(true)?;
                let (r, w) = stream.into_split();
                Ok((Box::new(r), Box::new(w)))
            }
        }
    }

    /// Starts listening. A Unix socket left behind by a crashed process is
    /// replaced; one that still answers is not. The socket file is made
    /// readable by its owner only, because it carries what people say.
    pub async fn bind(&self) -> std::io::Result<EndpointListener> {
        match self {
            Self::Unix(path) => {
                if path.exists() {
                    if UnixStream::connect(path).await.is_ok() {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::AddrInUse,
                            format!("{} is in use by another process", path.display()),
                        ));
                    }
                    std::fs::remove_file(path)?;
                }
                let listener = UnixListener::bind(path)?;
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
                Ok(EndpointListener::Unix(listener))
            }
            Self::Tcp(addr) => Ok(EndpointListener::Tcp(TcpListener::bind(addr).await?)),
        }
    }
}

/// A bound socket that accepts connections.
#[derive(Debug)]
pub enum EndpointListener {
    /// Listening on a Unix socket.
    Unix(UnixListener),
    /// Listening on TCP.
    Tcp(TcpListener),
}

impl EndpointListener {
    /// Waits for the next connection; returns its halves and a peer label for logs.
    pub async fn accept(&self) -> std::io::Result<(ReadHalf, WriteHalf, String)> {
        match self {
            Self::Unix(listener) => {
                let (stream, _) = listener.accept().await?;
                let (r, w) = stream.into_split();
                Ok((Box::new(r), Box::new(w), "unix".into()))
            }
            Self::Tcp(listener) => {
                let (stream, peer) = listener.accept().await?;
                stream.set_nodelay(true)?;
                let (r, w) = stream.into_split();
                Ok((Box::new(r), Box::new(w), peer.to_string()))
            }
        }
    }
}
