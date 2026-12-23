use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};
fn request(stream: &TcpStream, host: &str) -> Res<(&'static str, Vec<u8>)> {
    let err = |e: std::io::Error| e.to_string();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(err)?;
    let mut reader = BufReader::new(stream.take(1_100_000));
    let mut lines = reader.by_ref().lines();
    let first = lines.next().ok_or("Empty request")?.map_err(err)?;
    let mut headers = Map::new();
    for line in lines {
        let line = line.map_err(err)?;
        if line.is_empty() {
            break;
        }
        let (k, v) = line.split_once(':').ok_or("Bad header")?;
        headers.insert(k.to_ascii_lowercase(), v.trim().to_string());
    }
    if headers.get("host").map(String::as_str) != Some(host) {
        return Err("Invalid host".into());
    }
    if first == "GET / HTTP/1.1" {
        return Ok((
            "text/html",
            include_str!("editor.html")
                .replace("DEMO_SOURCE", include_str!("../examples/demo.eda"))
                .replace("MUX_SOURCE", include_str!("../examples/asic_world_mux.v"))
                .into_bytes(),
        ));
    }
    let file = first
        .strip_prefix("POST /")
        .and_then(|v| v.strip_suffix(" HTTP/1.1"))
        .ok_or("Unknown endpoint")?;
    if headers.get("origin") != Some(&format!("http://{host}")) {
        return Err("Invalid origin".into());
    }
    let size = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n <= 1_000_000)
        .ok_or("Invalid request size")?;
    let mut data = vec![0; size];
    reader.read_exact(&mut data).map_err(err)?;
    let src = std::str::from_utf8(&data).map_err(|_| "Expected UTF-8")?;
    if src.lines().count() > 2000 {
        return Err("Editor limit is 2000 lines".into());
    }
    let report = file == "report.html";
    let (mut files, _, _) = report::analyze(src, !report)?;
    Ok((
        if report {
            "text/html"
        } else {
            "application/octet-stream"
        },
        files.remove(file).ok_or("No such output for this design")?,
    ))
}
pub fn serve(open: bool) -> Res<bool> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let host = listener.local_addr().unwrap().to_string();
    let url = format!("http://{host}/");
    println!("{url}");
    if open {
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &url])
            .spawn();
        #[cfg(not(target_os = "windows"))]
        let _ = std::process::Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        })
        .arg(&url)
        .spawn();
    }
    for mut stream in listener.incoming().flatten() {
        let host = host.clone();
        std::thread::spawn(move || {
            let (status, mime, data) = match request(&stream, &host) {
                Ok((mime, data)) => ("200 OK", mime, data),
                Err(e) => ("400 Bad Request", "text/plain", e.into_bytes()),
            };
            let _=write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-Frame-Options: DENY\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",data.len()).and_then(|_|stream.write_all(&data));
        });
    }
    Ok(true)
}
