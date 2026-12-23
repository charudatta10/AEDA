use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    env, fs,
    path::PathBuf,
    process::ExitCode,
};
type Res<T> = Result<T, String>;
mod fab;
mod fpga;
mod gui;
mod rtl;
type Files = Map<&'static str, Vec<u8>>;
struct Mos {
    drain: String,
    gate: String,
    source: String,
    sign: f64,
    vt: f64,
    beta: f64,
}
type Segment = (String, i32, i32, i32, i32);
#[derive(Default)]
struct Design {
    mos: Map<String, Mos>,
    parts: Map<String, (bool, String, String, f64)>,
    places: Map<String, (i32, i32)>,
    tracks: Vec<Segment>,
    layers: Map<String, (i32, i32)>,
    boxes: Vec<(String, Segment)>,
    logic: Map<String, (Vec<String>, u16)>,
}
fn parse(src: &str) -> Res<Design> {
    if src
        .lines()
        .map(|l| l.split("//").next().unwrap().trim())
        .find(|l| !l.is_empty())
        .is_some_and(|l| l.split_whitespace().next() == Some("module"))
    {
        return fpga::synth(src);
    }
    let mut d = Design::default();
    for (i, line) in src.lines().enumerate() {
        let tokens = line
            .split('#')
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        let err = format!("Invalid or duplicate record on line {}", i + 1);
        let name = |s: &str| {
            if s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                Ok(s.to_owned())
            } else {
                Err(err.clone())
            }
        };
        let num = |s: &str, min| {
            s.parse::<i32>()
                .ok()
                .filter(|n| (min..=10000).contains(n))
                .ok_or(err.clone())
        };
        let coord = |s: &str| num(s, 0);
        let bad = match tokens.as_slice() {
            [] => continue,
            ["M", id, a, g, b, k, t, r] => {
                let pos = |s: &str| {
                    s.parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite() && *v > 0.)
                        .ok_or(err.clone())
                };
                let sign = match *k {
                    "N" => 1.,
                    "P" => -1.,
                    _ => return Err(err),
                };
                a == b
                    || d.parts.contains_key(*id)
                    || d.mos
                        .insert(
                            name(id)?,
                            Mos {
                                drain: name(a)?,
                                gate: name(g)?,
                                source: name(b)?,
                                sign,
                                vt: pos(t)?,
                                beta: pos(r)?,
                            },
                        )
                        .is_some()
            }
            [k @ ("R" | "V"), id, a, b, v] => {
                let value = v
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v > 0.)
                    .ok_or(err.clone())?;
                d.mos.contains_key(*id)
                    || a == b
                    || (*k == "V" && *b != "0")
                    || d.parts
                        .insert(name(id)?, (*k == "V", name(a)?, name(b)?, value))
                        .is_some()
            }
            ["place", id, x, y] => d.places.insert(name(id)?, (coord(x)?, coord(y)?)).is_some(),
            ["track", n, x, y, u, v] => {
                let (x, y, u, v) = (coord(x)?, coord(y)?, coord(u)?, coord(v)?);
                d.tracks
                    .push((name(n)?, x.min(u), y.min(v), x.max(u), y.max(v)));
                (x == u) == (y == v)
            }
            ["layer", l, w, s] => d
                .layers
                .insert(name(l)?, (num(w, 1)?, num(s, 1)?))
                .is_some(),
            ["rect", l, n, x, y, w, h] => {
                let (x, y) = (coord(x)?, coord(y)?);
                d.boxes
                    .push((name(l)?, (name(n)?, x, y, x + num(w, 1)?, y + num(h, 1)?)));
                false
            }
            ["lut", out, inputs @ .., hex] if (1..=4).contains(&inputs.len()) => {
                let word = u16::from_str_radix(hex, 16).map_err(|_| err.clone())?;
                u32::from(word) >= (1u32 << (1 << inputs.len()))
                    || d.logic
                        .insert(
                            name(out)?,
                            (inputs.iter().map(|n| name(n)).collect::<Res<_>>()?, word),
                        )
                        .is_some()
            }
            _ => true,
        };
        if bad {
            return Err(err);
        }
    }
    if src
        .lines()
        .all(|l| l.trim().is_empty() || l.trim().starts_with('#'))
    {
        return Err("Empty design".into());
    }
    Ok(d)
}
fn svg(title: &str, w: i32, h: i32, body: String) -> String {
    format!(
        "<h2>{title}</h2><svg viewBox='-2 -2 {} {}' xmlns='http://www.w3.org/2000/svg'>{body}</svg>",
        w + 4,
        h + 4
    )
}
fn dc(d: &Design, log: &mut String) -> Res<String> {
    if d.parts.is_empty() && d.mos.is_empty() {
        return Ok(String::new());
    }
    let mut fixed = Map::from([("0", 0.)]);
    let mut nodes = Set::new();
    let mut draw = String::new();
    for (i, (id, (source, a, b, v))) in d.parts.iter().enumerate() {
        nodes.extend([a.as_str(), b.as_str()]);
        if *source && fixed.insert(a, *v).is_some() {
            return Err(format!("Multiple sources at {a}"));
        }
        let shape = if *source {
            "<circle cx='200' cy='30' r='15'/><text x='200' y='35'>+ −</text>"
        } else {
            "<rect x='170' y='21' width='60' height='18'/>"
        };
        let unit = if *source { "V" } else { "Ω" };
        draw += &format!(
            "<g transform='translate(0 {})'><path d='M100 30H300'/>{shape}<text x='200' y='12'>{id} · {v} {unit}</text><text x='70' y='34'>{a}</text><text x='330' y='34'>{b}</text></g>",
            i * 55
        );
    }
    for (i, (id, q)) in d.mos.iter().enumerate() {
        nodes.extend([q.drain.as_str(), q.gate.as_str(), q.source.as_str()]);
        draw += &format!(
            "<text x='200' y='{}'>{id} · {}MOS · D={} G={} S={}</text>",
            (i + d.parts.len()) * 55 + 28,
            if q.sign > 0. { "N" } else { "P" },
            q.drain,
            q.gate,
            q.source
        );
    }
    let unknown: Map<_, _> = nodes
        .into_iter()
        .filter(|n| !fixed.contains_key(n))
        .enumerate()
        .map(|(i, n)| (n, i))
        .collect();
    let n = unknown.len();
    let mut m = vec![vec![0.; n + 1]; n];
    let mut linked: Set<_> = fixed.keys().copied().collect();
    loop {
        let before = linked.len();
        for (_, a, b, _) in d.parts.values() {
            if linked.contains(a.as_str()) || linked.contains(b.as_str()) {
                linked.extend([a.as_str(), b.as_str()]);
            }
        }
        for q in d.mos.values() {
            let (a, b) = (q.drain.as_str(), q.source.as_str());
            if linked.contains(a) || linked.contains(b) {
                linked.extend([a, b]);
            }
        }
        if linked.len() == before {
            break;
        }
    }
    for node in unknown.keys() {
        if !linked.contains(node) {
            return Err(format!("Floating node {node}"));
        }
    }
    for (source, a, b, r) in d.parts.values() {
        if *source {
            continue;
        }
        for (x, y) in [(a.as_str(), b.as_str()), (b, a)] {
            if let Some(&i) = unknown.get(x) {
                m[i][i] += 1. / r;
                if let Some(&j) = unknown.get(y) {
                    m[i][j] -= 1. / r
                } else {
                    m[i][n] += fixed[y] / r
                }
            }
        }
    }
    let base = m;
    let mut guess = vec![0.; n];
    let mut converged = false;
    for _ in 0..200 {
        let mut m = base.clone();
        let voltage = |s: &str| fixed.get(s).copied().unwrap_or_else(|| guess[unknown[s]]);
        for q in d.mos.values() {
            let (a, g, b) = (q.drain.as_str(), q.gate.as_str(), q.source.as_str());
            let v = q.sign * (voltage(a) - voltage(b));
            let u = (q.sign * (voltage(g) - voltage(b)) - q.vt).max(0.);
            let z = v.min(u);
            let current = q.sign * q.beta * z * (u - 0.5 * z);
            let gm = q.beta * z;
            let gd = q.beta * (u - z);
            let offset = current - gd * (voltage(a) - voltage(b)) - gm * (voltage(g) - voltage(b));
            for (node, polarity) in [(a, 1.), (b, -1.)] {
                if let Some(&i) = unknown.get(node) {
                    m[i][n] -= polarity * offset;
                    for (col, c) in [(a, gd + 1e-12), (g, gm), (b, -gd - gm - 1e-12)] {
                        if let Some(&j) = unknown.get(col) {
                            m[i][j] += polarity * c
                        } else {
                            m[i][n] -= polarity * c * fixed[col]
                        }
                    }
                }
            }
        }
        // Gauss-Jordan elimination with partial pivoting.
        for i in 0..n {
            let p = (i..n)
                .max_by(|&a, &b| m[a][i].abs().total_cmp(&m[b][i].abs()))
                .unwrap();
            m.swap(i, p);
            let pivot = m[i][i];
            if pivot == 0. || !pivot.is_finite() {
                return Err("Singular DC matrix".into());
            }
            for x in &mut m[i] {
                *x /= pivot
            }
            let row = m[i].clone();
            for (j, r) in m.iter_mut().enumerate() {
                if i != j {
                    let factor = r[i];
                    for (x, y) in r.iter_mut().zip(&row) {
                        *x -= factor * y
                    }
                }
            }
        }
        let mut delta = 0f64;
        for (x, row) in guess.iter_mut().zip(m) {
            let step = row[n] - *x;
            if !step.is_finite() {
                return Err("DC overflow".into());
            }
            delta = delta.max(step.abs());
            *x += if d.mos.is_empty() {
                step
            } else {
                step.clamp(-1., 1.)
            };
        }
        if d.mos.is_empty() || delta < 1e-9 {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err("MOS operating point did not converge".into());
    }
    for q in d.mos.values() {
        let v = |s: &str| fixed.get(s).copied().unwrap_or_else(|| guess[unknown[s]]);
        if q.sign * (v(&q.drain) - v(&q.source)) < -1e-8 {
            return Err("Reverse MOS orientation".into());
        }
    }
    for (node, i) in unknown {
        fixed.insert(node, guess[i]);
    }
    for (node, v) in fixed {
        if !v.is_finite() {
            return Err("DC overflow".into());
        }
        *log += &format!("{node} = {v:.6} V\n")
    }
    Ok(svg(
        "Schematic",
        400,
        (d.parts.len() + d.mos.len()) as i32 * 55,
        draw,
    ))
}
fn gap(a: &Segment, b: &Segment) -> i32 {
    (a.1 - b.3).max(b.1 - a.3).max(a.2 - b.4).max(b.2 - a.4)
}
fn layout(d: &Design, issues: &mut String) -> Res<String> {
    let mut result = String::new();
    if !d.tracks.is_empty() || !d.places.is_empty() {
        let ceiling = d
            .tracks
            .iter()
            .map(|s| s.4)
            .chain(d.places.values().map(|p| p.1))
            .max()
            .unwrap_or(0);
        let mut seg = d.tracks.clone();
        let mut body = String::new();
        let (mut w, mut h) = (0, 0);
        for (n, x, y, u, v) in &seg {
            w = w.max(*u);
            h = h.max(*v);
            let (y, v) = (ceiling - y, ceiling - v);
            body +=
                &format!("<path stroke-width='.45' d='M{x} {y}L{u} {v}'><title>{n}</title></path>")
        }
        for id in d.places.keys() {
            if !d.parts.contains_key(id) {
                return Err(format!("Unknown part {id}"));
            }
        }
        for (id, (_, a, b, _)) in &d.parts {
            let Some(&(x, y)) = d.places.get(id) else {
                *issues += &format!("unplaced {id}\n");
                continue;
            };
            w = w.max(x + 4);
            h = h.max(y);
            body += &format!(
                "<text font-size='1' x='{}' y='{}'>{id}</text>",
                x + 2,
                ceiling - y - 1
            );
            for (n, x) in [(a, x), (b, x + 4)] {
                seg.push((n.clone(), x, y, x, y));
                let y = ceiling - y;
                body += &format!(
                    "<circle cx='{x}' cy='{y}' r='.55' style='fill:#ffbd65'><title>{id} · {n}</title></circle>"
                )
            }
        }
        // Each touching pair joins two connected components of the same net.
        let mut groups: Vec<_> = (0..seg.len()).collect();
        for (i, a) in seg.iter().enumerate() {
            for (j, b) in seg[..i].iter().enumerate() {
                if gap(a, b) > 0 {
                    continue;
                }
                if a.0 != b.0 {
                    *issues += &format!(
                        "short {} / {} at {},{}\n",
                        a.0,
                        b.0,
                        a.1.max(b.1),
                        a.2.max(b.2)
                    )
                } else {
                    let (from, to) = (groups[i], groups[j]);
                    if from != to {
                        for g in &mut groups {
                            if *g == from {
                                *g = to
                            }
                        }
                    }
                }
            }
        }
        let mut pins = Map::new();
        for (s, g) in seg.iter().zip(groups).skip(d.tracks.len()) {
            if pins.insert(&s.0, g).is_some_and(|old| old != g) {
                *issues += &format!("open {}\n", s.0)
            }
        }
        result += &svg("PCB · mm", w, h, body);
    }
    for (layer, (width, space)) in &d.layers {
        let mut body = String::new();
        let (mut w, mut h) = (0, 0);
        for (i, (l, a)) in d.boxes.iter().enumerate() {
            if l != layer {
                continue;
            }
            let (n, x, y, u, v) = a;
            let (dx, dy) = (u - x, v - y);
            w = w.max(*u);
            h = h.max(*v);
            body += &format!(
                "<rect style='fill:#368eaa' x='{x}' y='{y}' width='{dx}' height='{dy}'/><text font-size='1' x='{}' y='{}'>{n}</text>",
                x + dx / 2,
                y + dy / 2
            );
            if dx.min(dy) < *width {
                *issues += &format!("width {l} {n}\n")
            }
            for (other, b) in &d.boxes[..i] {
                if l == other && n != &b.0 && gap(a, b) < *space {
                    *issues += &format!("spacing {l} {n} / {}\n", b.0)
                }
            }
        }
        result += &svg(&format!("IC · {layer}"), w, h, body)
    }
    for (l, _) in &d.boxes {
        if !d.layers.contains_key(l) {
            return Err(format!("Unknown layer {l}"));
        }
    }
    Ok(result)
}

mod report;
fn main() -> ExitCode {
    match report::run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
