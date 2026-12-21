use super::*;
fn point(x: i32, y: i32, op: u8) -> String {
    format!(
        "X{}Y{}D{op:02}*\n",
        i64::from(x) * 1000000,
        i64::from(y) * 1000000
    )
}
pub fn generate(d: &Design, f: &mut Files) -> Res<()> {
    if !d.boxes.is_empty() {
        let mut cif = String::from("DS 1 1 1;\n");
        for (l, (_, x, y, u, v)) in &d.boxes {
            if l.len() > 4
                || !l.starts_with(|c: char| c.is_ascii_uppercase())
                || !l
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            {
                return Err("CIF needs uppercase layer names with at most four characters".into());
            }
            cif += &format!("L {l};\nP {x} {y} {u} {y} {u} {v} {x} {v};\n")
        }
        cif += "DF;\nC 1;\nE\n";
        f.insert("layout.cif", cif.into_bytes());
    }
    if d.places.is_empty() && d.tracks.is_empty() {
        return Ok(());
    }
    if d.places.is_empty() || !d.mos.is_empty() {
        return Err("Board export requires placed parts and no simulation-only MOS devices".into());
    }
    let header = "%FSLAX46Y46*%\n%MOMM*%\n";
    let mut copper = format!("{header}%ADD10C,0.250*%\n%ADD11C,1.400*%\nG01*\nD10*\n");
    let mut drill = String::from("M48\nMETRIC\nT01C0.800\nG90\n%\nT01\n");
    let mut csv = String::from("Ref,X_mm,Y_mm,Pin1,Pin2\n");
    let (mut left, mut bottom, mut right, mut top) = (10000, 10000, 0, 0);
    let mut bounds = |x: i32, y: i32| {
        left = left.min(x - 3);
        bottom = bottom.min(y - 3);
        right = right.max(x + 3);
        top = top.max(y + 3)
    };
    let mut pads = vec![];
    for (n, x, y, u, v) in &d.tracks {
        if !d.parts.values().any(|(_, a, b, _)| a == n || b == n) {
            return Err(format!("Unknown track net {n}"));
        }
        bounds(*x, *y);
        bounds(*u, *v);
        copper += &point(*x, *y, 2);
        copper += &point(*u, *v, 1)
    }
    copper += "D11*\n";
    for (id, &(x, y)) in &d.places {
        let (_, a, b, _) = &d.parts[id];
        csv += &format!("{id},{x},{y},{a},{b}\n");
        for px in [x, x + 4] {
            if pads
                .iter()
                .any(|&(u, v): &(i32, i32)| (px - u).pow(2) + (y - v).pow(2) < 2)
            {
                return Err("Overlapping drill pads".into());
            }
            pads.push((px, y));
            bounds(px, y);
            copper += &point(px, y, 3);
            drill += &format!("X{px}.000Y{y}.000\n")
        }
    }
    if right >= 10000 || top >= 10000 {
        return Err("Board exceeds Gerber format".into());
    }
    let mut edge = format!("{header}%ADD10C,0.100*%\nG01*\nD10*\n");
    edge += &point(left, bottom, 2);
    for (x, y) in [(right, bottom), (right, top), (left, top), (left, bottom)] {
        edge += &point(x, y, 1)
    }
    for (name, s) in [
        ("front.gbr", copper + "M02*\n"),
        ("profile.gbr", edge + "M02*\n"),
        ("holes.drl", drill + "M30\n"),
        ("placement.csv", csv),
    ] {
        f.insert(name, s.into_bytes());
    }
    Ok(())
}
