use super::*;
fn logic(d: &Design) -> Res<String> {
    if d.logic.is_empty() {
        return Ok(String::new());
    }
    let inputs: Set<_> = d
        .logic
        .values()
        .flat_map(|(v, _)| v)
        .filter(|n| !d.logic.contains_key(*n))
        .collect();
    if inputs.len() > 8 {
        return Err("More than eight primary inputs".into());
    }
    let mut out = String::from("<h2>FPGA · LUT truth table</h2><pre>");
    for bits in 0usize..(1 << inputs.len()) {
        let mut values = Map::new();
        for (i, &n) in inputs.iter().enumerate() {
            values.insert(n, (bits >> i) & 1);
        }
        while values.len() < inputs.len() + d.logic.len() {
            let before = values.len();
            for (n, (args, word)) in &d.logic {
                if !values.contains_key(n) && args.iter().all(|a| values.contains_key(a)) {
                    let address = args
                        .iter()
                        .enumerate()
                        .fold(0, |acc, (i, a)| acc | (values[a] << i));
                    values.insert(n, usize::from(word >> address) & 1);
                }
            }
            if values.len() == before {
                return Err("Combinational loop".into());
            }
        }
        out += &inputs
            .iter()
            .copied()
            .chain(d.logic.keys())
            .map(|n| format!("{n}={}", values[n]))
            .collect::<Vec<_>>()
            .join(" ");
        out.push('\n');
    }
    Ok(out + "</pre>")
}
pub fn analyze(src: &str, export: bool) -> Res<(Files, bool, String)> {
    let d = parse(src)?;
    let mut log = String::new();
    let mut issues = String::new();
    let schematic = dc(&d, &mut log)?;
    let drawings = layout(&d, &mut issues)?;
    let table = logic(&d)?;
    let status = if issues.is_empty() {
        "Checks passed"
    } else {
        "Design violations"
    };
    let html = format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>AEDA · Design report</title>
<style>body{{background:#091422;color:#dcebf6;font:16px system-ui;max-width:960px;margin:4% auto;padding:16px}}h1{{letter-spacing:3px}}h2{{font-size:18px;color:#81ded7}}pre,svg{{display:block;box-sizing:border-box;background:#122338;border-radius:12px;padding:18px;overflow:auto;width:100%;line-height:1.65}}svg{{max-height:460px;stroke:#63d6cc;fill:#122338;font:12px monospace;text-anchor:middle}}path,rect,circle{{vector-effect:non-scaling-stroke;stroke-width:2}}text{{fill:#ebf4ff;stroke:none}}path:hover,rect:hover,circle:hover{{stroke:#ffbd65}}</style>
<h1>AEDA</h1><h2>{status}</h2><pre>{issues}{log}</pre>{schematic}{drawings}{table}</html>"#
    );

    let mut files = Files::new();
    if export {
        if !issues.is_empty() {
            return Err(issues);
        }
        fab::generate(&d, &mut files)?;
        fpga::pack(&d, &mut files)?;
    }
    files.insert("report.html", html.into_bytes());
    Ok((files, issues.is_empty(), format!("{status}\n{issues}{log}")))
}
pub fn run() -> Res<bool> {
    let args = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let io = |e: std::io::Error| e.to_string();
    let eq = |p: &PathBuf, s: &str| p.as_os_str() == s;
    let (input, output, export) = match args.as_slice() {
        [] => return gui::serve(true),
        [a] if eq(a, "gui") => return gui::serve(false),
        [a, rest @ ..] if eq(a, "rtl") => return rtl::run(rest),
        [a, rest @ ..] if eq(a, "pr") => return rtl::reconfigure(rest),
        [a, b, c] if eq(a, "sim") => {
            let pins = c
                .to_string_lossy()
                .parse()
                .map_err(|_| "Expected input mask 0..255")?;
            println!("{}", fpga::simulate(&fs::read(b).map_err(io)?, pins)?);
            return Ok(true);
        }
        [a, b, c] if eq(a, "export") => (b, c, true),
        [a, b] => (a, b, false),
        _ => {
            return Err(
                "Usage: aeda gui | INPUT OUTPUT.html | export INPUT DIR | sim FILE MASK | rtl sim TOP NEW_DIR SOURCE... | rtl synth SCRIPT.ys | pr export NEW_DIR | pr hex FABRIC.bin NEW_FILE.hex".into(),
            );
        }
    };
    let path = input.canonicalize().map_err(io)?;
    if output.canonicalize().is_ok_and(|p| p == path) {
        return Err("Choose a separate output file".into());
    }
    let (files, ok, log) = analyze(&fs::read_to_string(input).map_err(io)?, export)?;
    if export {
        fs::create_dir(output).map_err(io)?;
        for (name, data) in files {
            fs::write(output.join(name), data).map_err(io)?
        }
    } else {
        fs::write(output, &files["report.html"]).map_err(io)?
    }
    println!("{log}");
    Ok(ok)
}
