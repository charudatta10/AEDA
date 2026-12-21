use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
const BIN: &str = env!("CARGO_BIN_EXE_aeda");
fn run(src: &str, status: i32) -> String {
    static ID: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "aeda-{}-{}",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("input"), src).unwrap();
    let r = Command::new(BIN)
        .current_dir(&dir)
        .args(["input", "out"])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(status), "{src} {r:?}");
    let html = fs::read_to_string(dir.join("out")).unwrap_or_default();
    if status == 2 {
        assert!(html.is_empty() && !r.stderr.is_empty())
    } else {
        assert!(html.contains("</html>") && !r.stdout.is_empty())
    }
    fs::remove_dir_all(dir).unwrap();
    html
}
#[test]
fn combined() {
    let s = run(include_str!("../examples/demo.eda"), 0);
    assert!(s.contains("out = 2.500000 V"));
    assert!(s.matches("<svg").count() >= 3);
    assert!(s.contains("sum"))
}
#[test]
fn ladder() {
    let s = run("V v a 0 9\nR r a b 10\nR s b c 10\nR t c 0 10", 0);
    assert!(s.contains("c = 3.000000 V") && s.contains("b = 6.000000 V"))
}
#[test]
fn invalid() {
    for src in [
        "",
        "# empty",
        "bad",
        "R",
        "R a a b 1",
        "V x a b 2",
        "V x 0 0 2",
        "V x a 0 NaN",
        "V x a 0 1\nV y a 0 2",
        "R x a 0 0",
        "R x a 0 1\nR x a 0 2",
        "place x 1 2",
        "track a 0 0 1 1",
        "rect X a 0 0 1 1",
        "layer M 0 1",
        "layer M 1 1\nlayer M 1 1",
        "lut x x 2",
        "lut x y 2\nlut y x 2",
        "lut x a 4",
        "lut x a 2\nlut x b 1",
        "lut x a b c d e 0",
        "lut x a b c d 0\nlut y e f g h 0\nlut z i 0",
        "lut <x> a 2",
        "place x 10001 1",
        "track x 1 1 1 1",
    ] {
        run(src, 2);
    }
}
#[test]
fn mask() {
    for (x, status) in [(6, 1), (7, 0)] {
        run(
            &format!("layer m 2 3\nrect m a 0 0 4 2\nrect m b {x} 0 2 2"),
            status,
        );
    }
    assert!(run("layer m 2 3\nrect m a 0 0 1 2", 1).contains("width"));
    run("layer m 2 3\nrect m a 0 0 2 2\nrect m a 1 1 2 2", 0);
}
#[test]
fn board() {
    let base = "R r a 0 1\nR s a 0 1\nplace r 0 0\nplace s 0 8\n";
    assert!(run(base, 1).contains("open"));
    let ok = format!("{base}track a 0 0 0 4\ntrack a 0 8 0 4\ntrack 0 4 8 4 0\n");
    run(&ok, 0);
    for t in ["track a 0 4 6 4", "track a 4 1 4 5", "track a 4 0 9 0"] {
        assert!(run(&format!("{ok}{t}"), 1).contains("short"))
    }
    run("R r a 0 1\nplace r 0 0\nplace r 1 0", 2);
    run("R r a 0 1\nplace r 0 0\nR s a 0 1", 1);
}
#[test]
fn logic() {
    let s = run("lut inv xor 1\nlut xor a b 6", 0);
    for row in [
        "a=0 b=0 inv=1 xor=0",
        "a=1 b=0 inv=0 xor=1",
        "a=0 b=1 inv=0 xor=1",
        "a=1 b=1 inv=1 xor=0",
    ] {
        assert!(s.contains(row))
    }
    assert!(run("lut f a b 2", 0).contains("a=1 b=0 f=1"))
}
#[test]
fn io() {
    for args in [
        vec!["unknown"],
        vec!["missing", "out"],
        vec!["Cargo.toml", "Cargo.toml"],
        vec!["examples/demo.eda", "missing-dir/out"],
    ] {
        assert_eq!(
            Command::new(BIN).args(args).output().unwrap().status.code(),
            Some(2)
        )
    }
}
