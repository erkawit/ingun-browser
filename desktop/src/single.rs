//! One browser process per profile. A second launch hands its URLs to the first and exits.

use std::{
    fs,
    hash::{BuildHasher, Hasher, RandomState},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

/// Returns false when a running browser took over the request.
pub fn claim(dir: &Path, urls: &[String], on_open: impl Fn(Vec<String>) + Send + 'static) -> bool {
    let file = dir.join("instance");
    if let Ok(text) = fs::read_to_string(&file)
        && let Some((port, token)) = text.split_once(' ')
        && let Ok(port) = port.parse::<u16>()
        && hand_over(port, token, urls).is_some()
    {
        return false;
    }
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else { return true };
    let Ok(address) = listener.local_addr() else { return true };
    let token = format!("{:016x}{:016x}", RandomState::new().build_hasher().finish(), RandomState::new().build_hasher().finish());
    let _ = fs::create_dir_all(dir);
    if write_private(&file, &format!("{} {token}", address.port())).is_err() {
        return true;
    }
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                // The token proves the sender can read this user's profile folder.
                let mut lines = BufReader::new((&stream).take(64 * 1024)).lines().map_while(Result::ok);
                if lines.next().as_deref() == Some(token.as_str()) {
                    let urls = lines.take_while(|l| !l.is_empty()).collect();
                    let _ = (&stream).write_all(b"ok");
                    on_open(urls);
                }
            }
        })
        .ok();
    true
}

fn hand_over(port: u16, token: &str, urls: &[String]) -> Option<()> {
    let mut stream = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(500)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    stream.write_all(format!("{token}\n{}\n\n", urls.join("\n")).as_bytes()).ok()?;
    let mut reply = [0; 2];
    stream.read_exact(&mut reply).ok()?;
    (&reply == b"ok").then_some(())
}

fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_launch_hands_over() {
        let dir = std::env::temp_dir().join(format!("ingun-single-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(claim(&dir, &[], move |urls| tx.send(urls).unwrap()));
        assert!(!claim(&dir, &["https://a.example/".into()], |_| ()));
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), ["https://a.example/"]);
    }
}
