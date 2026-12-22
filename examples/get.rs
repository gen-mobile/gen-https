//! Fetch a page: `cargo run --example get -- https://example.com/`
//!
//! gen has no operating system below it and looks names up over HTTPS
//! (`doh`); here the computer's own TCP and names do.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{SystemTime, UNIX_EPOCH};

use gen_https::{Client, Error, Request, Stream, Url};

struct Tcp(TcpStream);

fn error(e: std::io::Error) -> Error {
    Error(e.to_string())
}

impl Stream for Tcp {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.0.write_all(bytes).map_err(error)
    }
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.0.read(buf).map_err(error)
    }
}

/// The date, to check certificates with.
fn clock() -> Option<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

fn main() -> Result<(), Error> {
    let text = std::env::args().nth(1).unwrap_or(String::from("https://example.com/"));
    let url = Url::parse(&text).map_err(|e| Error(String::from(e.message())))?;
    let mut stream = Tcp(TcpStream::connect((url.host(), url.port())).map_err(error)?);
    let page = Client::new(clock).fetch(&mut stream, &Request::get(&url, 64 * 1024))?;
    println!("{}\n{}", page.status, String::from_utf8_lossy(&page.body));
    Ok(())
}
