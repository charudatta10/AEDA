use super::*;
use std::{
    io::Write,
    path::Path,
    process::{Command, ExitStatus},
};

fn io_error(error: std::io::Error) -> String {
    error.to_string()
}

fn execute(tool: &str, command: &mut Command) -> Res<ExitStatus> {
    command.status().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            format!("Cannot find {tool}. Install it and add it to PATH.")
        } else {
            format!("Cannot run {tool}: {error}")
        }
    })
}

pub fn run(args: &[PathBuf]) -> Res<bool> {
    match args {
        [mode, top, dir, sources @ ..] if mode.as_os_str() == "sim" && !sources.is_empty() => {
            let top = top.to_str().ok_or("Invalid Verilog top module name")?;
            let mut name = top.bytes();
            if !name
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
                || !name.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
            {
                return Err("Use a simple Verilog identifier for TOP".into());
            }
            let sources = sources
                .iter()
                .map(|source| {
                    if !source.is_file() {
                        return Err(format!("Source is not a file: {}", source.display()));
                    }
                    std::path::absolute(source).map_err(io_error)
                })
                .collect::<Res<Vec<_>>>()?;
            let image = std::path::absolute(dir.join("simulation.vvp")).map_err(io_error)?;
            fs::create_dir(dir).map_err(io_error)?;
            let status = execute(
                "iverilog",
                Command::new("iverilog")
                    .args(["-g2012", "-grelative-include", "-s", top, "-o"])
                    .arg(&image)
                    .args(sources),
            )?;
            if !status.success() {
                return Err(format!("Icarus Verilog compilation failed ({status})"));
            }
            Ok(execute("vvp", Command::new("vvp").arg(image))?.success())
        }
        [mode, script] if mode.as_os_str() == "synth" => {
            let script = std::path::absolute(script).map_err(io_error)?;
            let status = execute("yosys", Command::new("yosys").arg("-s").arg(script))?;
            if !status.success() {
                return Err(format!("Yosys synthesis failed ({status})"));
            }
            Ok(true)
        }
        _ => Err("Usage: aeda rtl sim TOP NEW_DIR SOURCE... | rtl synth SCRIPT.ys".into()),
    }
}

pub fn reconfigure(args: &[PathBuf]) -> Res<bool> {
    match args {
        [mode, dir] if mode.as_os_str() == "export" => {
            fs::create_dir(dir).map_err(io_error)?;
            for (name, source) in [
                ("fabric.v", include_str!("fabric.v")),
                ("regions.v", include_str!("regions.v")),
            ] {
                fs::write(dir.join(name), source).map_err(io_error)?;
            }
        }
        [mode, input, output] if mode.as_os_str() == "hex" => {
            let bytes = fs::read(input).map_err(io_error)?;
            fpga::simulate(&bytes, 0)?;
            write_hex(output, &bytes)?;
        }
        _ => return Err("Usage: aeda pr export NEW_DIR | pr hex FABRIC.bin NEW_FILE.hex".into()),
    }
    Ok(true)
}

fn write_hex(path: &Path, bytes: &[u8]) -> Res<()> {
    let mut hex = String::new();
    for byte in bytes {
        hex.push_str(&format!("{byte:02x}\n"));
    }
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(hex.as_bytes()))
        .map_err(io_error)
}
