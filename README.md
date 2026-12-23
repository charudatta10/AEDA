# AEDA

[Documentation and tutorials](https://charudatta10.github.io/AEDA/) · [Sample report](https://charudatta10.github.io/AEDA/report.html) · [Windows release](https://github.com/charudatta10/AEDA/releases/tag/v0.2.0)

AEDA is an offline Rust toolkit for small electronic designs. Use it to solve DC circuits, check board connections and layout rules, or map combinational Verilog to a soft FPGA.

## Run the example

With Rust and Cargo installed, run these commands from the repository root.

```sh
cargo run -- examples/demo.eda demo.html
cargo test
cargo build --release
```

Open `demo.html` in a browser to inspect the drawings and computed results. The [sample report](https://charudatta10.github.io/AEDA/report.html) lets you explore the output before building. The [tests](tests/) cover the command-line interface.

For an optional browser test, install Chrome and run `uv run --no-project --with playwright==1.66.1 python tests/browser.py` after a release build. Set `AEDA_BIN` to override the executable path for a custom target. The Rust executable itself has no external crate dependencies.

## How a design becomes a report

```mermaid
flowchart LR
  E[EDA records] --> D[Design model]
  D --> C[DC solver]
  D --> L[Board and layout checks]
  D --> T[LUT evaluation]
  C --> H[HTML report]
  L --> H
  T --> H
  V[Verilog subset] --> M[LUT mapping]
  M --> F[AEDA16 configuration]
```

**Check the DC solver.** Save the three records in the first example below as `divider.eda` and run `cargo run -- divider.eda divider.html`. Two equal 1 kΩ resistors divide the 5 V supply in half, so the expected voltage at `out` is **2.500000 V**. This gives you a reference value to compare with the report.

## Capture a design

Use one record per line, whitespace between fields and # for comments. Names are case sensitive ASCII letters, digits or underscores. Coordinates are nonnegative integer grid units up to 10000. All sizes and electrical values must be positive. Sections are independent and optional.

```
V supply vin 0 5
R top vin out 1000
R bottom out 0 1000
```

V fixes a node relative to ground (0) in volts. R connects two nodes in ohms. Each part has two pins numbered 1 and 2 in node order. Matching labels connect schematic terminals. The DC solver uses nodal analysis and prints volts to six decimals. Every resistor network needs a path to ground or a fixed voltage.

```
place top 10 10
place bottom 30 10
track out 14 10 30 10
```

PCB coordinates are mm. Pin 1 is at the placement origin and pin 2 is 4 mm right. Use axis-aligned single-layer tracks. If any PCB records exist, place all parts. Checks cover coincident pads on different nets, track intersections, wrong-net pad hits and disconnected pins. Geometry uses centerlines with zero clearance.

```
layer M1 2 3
rect M1 out 0 0 10 4
```

IC units are abstract process grid steps. Declare minimum width and spacing for each layer. Rectangles specify layer, net, x, y, width and height. Different nets on one layer must have at least the specified gap on one axis. Same-net shapes may merge.

```
lut sum a b 6
lut carry a b 8
```

Each FPGA LUT has an output, one to four input names and a hexadecimal initialization word. Input one is the least significant address bit. Undriven inputs become primary inputs. The report enumerates all combinations for up to eight primary inputs and resolves cascades regardless of definition order.

## Outputs and limits

Use `aeda INPUT OUTPUT.html` with separate paths. A successful run writes or replaces the report and prints results. Rule violations produce a report and exit 1. Invalid designs and I/O errors exit 2. Use small, well-conditioned designs. This prototype provides labeled schematic capture, board and mask layout inspection, linear DC simulation and combinational LUT verification. See the v0.2 workflows below.

On Windows with MinGW and the GNU Rust toolchain installed, use `cargo +stable-gnu test` and `cargo +stable-gnu build --release` if the default MSVC linker is unavailable.

## v0.2 workflows

Run aeda gui (or double-click aeda.exe) and open the printed local address. Load a file, edit the design, run the analysis, save source or download individual exports. The browser communicates only with a loopback server. Close the terminal to stop it. Edits stay in memory until saved.

Run aeda export INPUT NEW_DIRECTORY to produce all applicable files and report.html. Fix design violations first. The directory must be new to prevent overwriting previous work.

* PCB exports include front copper and profile Gerbers, metric Excellon holes and a placement CSV. Fixed geometry uses 0.25 mm tracks, 1.4 mm pads, 0.8 mm holes, 3 mm margin around the bounding box and increasing Y upwards in manufacturing coordinates. V is a two-pin supply connector. No solder mask or silk. Check footprints, polarity, clearances, drill plating and board orientation with your fabricator before production.
* IC export uses Caltech Intermediate Form (CIF) polygons. One grid step equals 10 nm. Use uppercase alphanumeric layer names up to four characters. Supply the process mapping independently.
* Add M id drain gate source N|P threshold beta for simulation-only MOS devices. Threshold is a positive magnitude in volts and beta is in A/V². Example below. The solver uses damped Newton iteration, square-law triode/saturation currents and 1 pS drain-source leakage. Body effect, reverse operation, capacitances, temperature and transient behavior are excluded. Use explicit source orientation and a DC path for every gate.

```
V power dd 0 5
R load dd y 1000
M pull y dd 0 N 1 0.001
```

### Logic synthesis and configuration

Pass a .v file or paste a single module into the editor. Use scalar ANSI ports with a direction per port, optional scalar wire declarations and one continuous assignment per driven signal. Supported operators in precedence order are ~ & ^ | and parentheses. Each assignment maps to a LUT with one to four distinct identifiers. No clocks, constants, vectors, procedural blocks or implicit nets.

```
module add(input a, input b, output sum, output carry);
assign sum = a ^ b;
assign carry = a & b;
endmodule
```

AEDA16 is a soft FPGA with eight input pins and sixteen cascaded LUT4 cells. Exports include mapped.eda, pins.txt, fabric.v and fabric.bin. Every cell is observable. Feed the 96 bytes in file order, least significant bit first, on rising clk edges with load high. Hold load low during evaluation. Each cell stores four one-byte selectors (0–7 inputs, 8 onward earlier cells) and a little-endian 16-bit truth word. Short LUTs repeat their truth table. Unused cells output zero. Run aeda sim fabric.bin 3 for decimal input mask 3. Output is a decimal mask with bit i corresponding to cell i. The bitstream configures the supplied fabric, which must already be implemented on any physical host.
