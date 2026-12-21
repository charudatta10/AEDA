use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Command, Output, Stdio},
};
const BIN: &str = env!("CARGO_BIN_EXE_aeda");
fn job(name: &str, src: &str) -> (std::path::PathBuf, Output) {
    let p = std::env::temp_dir().join(format!(
        "aeda2-{}-{name}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&p).unwrap();
    fs::write(p.join("in"), src).unwrap();
    let r = Command::new(BIN)
        .current_dir(&p)
        .args(["export", "in", "out"])
        .output()
        .unwrap();
    (p.join("out"), r)
}
fn good(name: &str, src: &str) -> std::path::PathBuf {
    let (p, r) = job(name, src);
    assert!(r.status.success(), "{r:?}");
    p
}
#[test]
fn fab() {
    let p = good("fab", include_str!("../examples/demo.eda"));
    for (f, t) in [
        ("front.gbr", "X10000000Y10000000D03*"),
        ("profile.gbr", "X7000000Y7000000D02*"),
        ("holes.drl", "X10.000Y10.000"),
        ("placement.csv", "top,10,20"),
        ("layout.cif", "L M1;"),
        ("report.html", "2.500000"),
    ] {
        assert!(fs::read_to_string(p.join(f)).unwrap().contains(t))
    }
    assert!(
        !Command::new(BIN)
            .args(["export", "examples/demo.eda"])
            .arg(p)
            .output()
            .unwrap()
            .status
            .success()
    )
}
#[test]
fn mos() {
    for (src, want) in [
        (
            "V v dd 0 5\nV g in 0 2\nR r dd y 1000\nM m y in 0 N 1 0.001",
            "4.500000",
        ),
        (
            "V v dd 0 5\nR r dd y 1000\nM m y dd 0 N 1 0.001",
            "1.127017",
        ),
        ("V v dd 0 5\nR r y 0 1000\nM m y 0 dd P 1 0.001", "3.872983"),
        ("V v dd 0 5\nR r dd y 1000\nM m y 0 0 N 1 0.001", "5.000000"),
    ] {
        let p = good("mos", src);
        assert!(
            fs::read_to_string(p.join("report.html"))
                .unwrap()
                .contains(&format!("y = {want} V"))
        )
    }
}
#[test]
fn synthesis() {
    let p = good(
        "hdl",
        "module demo(input a,input b,output z); wire t; assign z = ~t; assign t = a ^ b; endmodule",
    );
    let bit = p.join("fabric.bin");
    let bytes = fs::read(&bit).unwrap();
    assert_eq!(bytes.len(), 96);
    assert_eq!(&bytes[4..7], &[0x66, 0x66, 8]);
    assert!(
        fs::read_to_string(p.join("fabric.v"))
            .unwrap()
            .contains("module aeda16")
    );
    for (i, y) in ["2", "1", "1", "2"].iter().enumerate() {
        let r = Command::new(BIN)
            .arg("sim")
            .arg(&bit)
            .arg(i.to_string())
            .output()
            .unwrap();
        assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), *y)
    }
    fs::write(&bit, [255; 96]).unwrap();
    assert!(
        !Command::new(BIN)
            .arg("sim")
            .arg(bit)
            .arg("0")
            .output()
            .unwrap()
            .status
            .success()
    )
}
#[test]
fn errors() {
    for src in [
        "module x(input a,output b); assign b = c; endmodule",
        "module x(input a,output b); assign b = a & ; endmodule",
        "module x(input a,output b); endmodule",
        "M m d g 0 N 1 2",
        "M m d 0 0 X 1 2",
        "R r a 0 1\nR s a 0 1\nplace r 0 0\nplace s 0 10",
    ] {
        let (p, r) = job("bad", src);
        assert!(!r.status.success() && !p.exists(), "{src}")
    }
}
#[test]
fn gui() {
    let mut child = Command::new(BIN)
        .arg("gui")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let url = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let host = url.trim_start_matches("http://").trim_end_matches('/');
    let request = |path: &str, data: &str| {
        let mut stream = TcpStream::connect(host).unwrap();
        write!(stream,"POST /{path} HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Length: {}\r\n\r\n{data}",data.len()).unwrap();
        let mut s = String::new();
        stream.read_to_string(&mut s).unwrap();
        s
    };
    let ok = request("report.html", "V v a 0 3");
    let bad = request("report.html", "bad");
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(ok.contains("3.000000 V") && bad.contains("400 Bad"))
}
