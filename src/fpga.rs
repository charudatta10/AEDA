use super::*;
struct Parser<'a> {
    tokens: std::collections::VecDeque<&'a str>,
}
impl<'a> Parser<'a> {
    fn take(&mut self) -> Res<&'a str> {
        self.tokens
            .pop_front()
            .ok_or("Unexpected end of HDL".into())
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.tokens.front() == Some(&s) {
            self.tokens.pop_front();
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Res<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("Expected {s}"))
        }
    }
    fn id(&mut self) -> Res<&'a str> {
        let s = self.take()?;
        if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !matches!(
                s,
                "input" | "output" | "wire" | "assign" | "module" | "endmodule"
            )
        {
            Ok(s)
        } else {
            Err(format!("Invalid identifier {s}"))
        }
    }
    // Evaluate every input combination in parallel in a 16-bit word.
    fn expr(&mut self, min: u8, names: &mut Vec<&'a str>, depth: usize) -> Res<u16> {
        if depth > 128 {
            return Err("Expression too deep".into());
        }
        let mut v = if self.eat("~") {
            !self.expr(4, names, depth + 1)?
        } else if self.eat("(") {
            let a = self.expr(1, names, depth + 1)?;
            self.need(")")?;
            a
        } else {
            let n = self.id()?;
            if !names.contains(&n) {
                names.push(n)
            }
            let i = names.iter().position(|x| *x == n).unwrap();
            *[0xaaaa, 0xcccc, 0xf0f0, 0xff00]
                .get(i)
                .ok_or("More than four LUT inputs")?
        };
        loop {
            let p = match self.tokens.front().copied() {
                Some("|") => 1,
                Some("^") => 2,
                Some("&") => 3,
                _ => break,
            };
            if p < min {
                break;
            }
            self.take()?;
            let rhs = self.expr(p + 1, names, depth + 1)?;
            v = match p {
                1 => v | rhs,
                2 => v ^ rhs,
                _ => v & rhs,
            };
        }
        Ok(v)
    }
}
pub fn synth(src: &str) -> Res<Design> {
    let mut s = String::new();
    for line in src.lines() {
        for c in line.split("//").next().unwrap().chars() {
            if "(),;=~&|^".contains(c) {
                s.push(' ');
                s.push(c);
                s.push(' ')
            } else {
                s.push(c)
            }
        }
        s.push(' ')
    }
    let mut p = Parser {
        tokens: s.split_whitespace().collect(),
    };
    p.need("module")?;
    p.id()?;
    p.need("(")?;
    let mut ports = Map::new();
    loop {
        let dir = p.take()?;
        if !matches!(dir, "input" | "output") || ports.insert(p.id()?, dir).is_some() {
            return Err("Invalid port declaration".into());
        }
        if p.eat(")") {
            break;
        }
        p.need(",")?
    }
    p.need(";")?;
    while p.eat("wire") {
        if ports.insert(p.id()?, "wire").is_some() {
            return Err("Duplicate wire".into());
        }
        p.need(";")?
    }
    let mut d = Design::default();
    while p.eat("assign") {
        let target = p.id()?;
        p.need("=")?;
        let mut names = vec![];
        let bits = p.expr(1, &mut names, 0)?;
        p.need(";")?;
        if !matches!(ports.get(target), Some(&"wire" | &"output"))
            || names.iter().any(|n| !ports.contains_key(n))
            || d.logic.contains_key(target)
        {
            return Err(format!("Invalid assignment to {target}"));
        }
        let mask = ((1u32 << (1 << names.len())) - 1) as u16;
        d.logic.insert(
            target.into(),
            (names.into_iter().map(String::from).collect(), bits & mask),
        );
    }
    p.need("endmodule")?;
    if !p.tokens.is_empty()
        || !ports.values().any(|x| *x == "output")
        || ports
            .iter()
            .any(|(n, k)| *k != "input" && !d.logic.contains_key(*n))
    {
        return Err("Missing driver, missing output or trailing HDL".into());
    }
    Ok(d)
}
pub fn simulate(bytes: &[u8], pins: u8) -> Res<u16> {
    if bytes.len() != 96 {
        return Err("Expected 96 configuration bytes".into());
    }
    let mut wires = u32::from(pins);
    for (i, c) in bytes.as_chunks::<6>().0.iter().enumerate() {
        let mut addr = 0;
        for (j, &sel) in c[..4].iter().enumerate() {
            if sel as usize >= 8 + i {
                return Err("Illegal selector".into());
            }
            addr |= ((wires >> sel) & 1) << j
        }
        let word = u16::from_le_bytes([c[4], c[5]]);
        wires |= u32::from((word >> addr) & 1) << (8 + i)
    }
    Ok((wires >> 8) as u16)
}
pub fn pack(d: &Design, files: &mut Files) -> Res<()> {
    if d.logic.is_empty() {
        return Ok(());
    }
    if d.logic.len() > 16 {
        return Err("Fabric capacity exceeded".into());
    }
    let inputs: Set<_> = d
        .logic
        .values()
        .flat_map(|(v, _)| v)
        .filter(|n| !d.logic.contains_key(*n))
        .collect();
    if inputs.len() > 8 {
        return Err("Too many pins".into());
    }
    let mut pins = String::new();
    let mut mapped = String::new();
    let mut wires = Map::new();
    for (i, n) in inputs.into_iter().enumerate() {
        wires.insert(n, i as u8);
        pins += &format!("input {i} {n}\n")
    }
    let mut bytes = vec![0; 96];
    for i in 0..d.logic.len() {
        let (n, (args, word)) = d
            .logic
            .iter()
            .find(|(n, (a, _))| !wires.contains_key(*n) && a.iter().all(|v| wires.contains_key(v)))
            .ok_or("Logic cycle")?;
        for (j, a) in args.iter().enumerate() {
            bytes[6 * i + j] = wires[a]
        }
        let mut expanded = *word;
        for k in args.len()..4 {
            expanded |= expanded << (1 << k)
        }
        bytes[6 * i + 4..6 * i + 6].copy_from_slice(&expanded.to_le_bytes());
        wires.insert(n, 8 + i as u8);
        pins += &format!("cell {i} {n}\n");
        mapped += &format!("lut {n} {} {word:X}\n", args.join(" "));
    }
    files.insert("fabric.bin", bytes);
    files.insert("fabric.v", include_bytes!("fabric.v").to_vec());
    files.insert("pins.txt", pins.into_bytes());
    files.insert("mapped.eda", mapped.into_bytes());
    Ok(())
}
