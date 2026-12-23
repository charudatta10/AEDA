# AEDA

[Documentation and tutorials](https://charudatta10.github.io/AEDA/) · [Sample report](https://charudatta10.github.io/AEDA/report.html) · [Windows release](https://github.com/charudatta10/AEDA/releases/tag/v0.2.0)

One offline Rust executable for small electronic designs. Build with `cargo build --release` or run the example with `cargo run -- examples/demo.eda demo.html`. Open demo.html in a browser to inspect the drawings and results. Run `cargo test` for the command-line contract.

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

## Design IP examples

### ASIC World 2:1 multiplexer

Choose **2:1 mux** in the editor or export [the Verilog example](examples/asic_world_mux.v) from the command line. The circuit selects `d0` when `sel` is low and `d1` when `sel` is high. It maps to one LUT. [ASIC World gate-level mux example](https://www.asic-world.com/examples/verilog/mux_gates.html)

```
cargo run -- export examples/asic_world_mux.v mux-build
cargo run -- sim mux-build/fabric.bin 5
```

Input mask 5 sets `d0=1`, `d1=0` and `sel=1`, so the simulator prints `0`. Input mask 6 selects a high `d1` and prints `1`.

### ASIC World Verilog catalog

The local files use scalar continuous assignments so they can be opened in the AEDA editor or exported with its CLI. To try the decoder, run `cargo run -- export examples/asic_world_decoder.v decoder-build`. Inspect `report.html` for the truth table and `pins.txt` for the bit mapping. Input mask 2 sets `a1=1` and `a0=0`, so only `y2` goes high.

| ASIC World topic | How to run |
| --- | --- |
| [Decoder and encoders](https://www.asic-world.com/examples/verilog/decoder_encoder.html) | [2-to-4 decoder](examples/asic_world_decoder.v), [4-to-2 priority encoder](examples/asic_world_encoder.v) |
| [Mux](https://www.asic-world.com/examples/verilog/mux.html) | [2:1 mux](examples/asic_world_mux.v) |
| [Flip-flops and latches](https://www.asic-world.com/examples/verilog/flip_flop.html) | External Verilog simulator |
| [Counters](https://www.asic-world.com/examples/verilog/counters.html) | External Verilog simulator |
| [Memories](https://www.asic-world.com/examples/verilog/memories.html) | [RAM and ROM examples](examples/asic_world_memories.v) via the sequential RTL flow below |
| [Parity and CRC](https://www.asic-world.com/examples/verilog/parity_crc.html) | [4-bit even parity](examples/asic_world_parity.v). Use an external Verilog simulator for the upstream CRC examples. |
| [Switch primitives](https://www.asic-world.com/examples/verilog/switch.html) | Verilog simulator with switch primitive support |
| [Gate primitives](https://www.asic-world.com/examples/verilog/gate.html) | [Basic gates](examples/asic_world_gates.v) expressed as continuous assignments |
| [User-defined primitives](https://www.asic-world.com/examples/verilog/udp.html) | Verilog simulator with UDP support |
| [PLI examples](https://www.asic-world.com/examples/verilog/pli.html) | Verilog simulator and compatible PLI build tools |
| [Verilog UART model](https://www.asic-world.com/examples/verilog/uart.html) | External Verilog simulator |
| [Verilog arbiter model](https://www.asic-world.com/examples/verilog/arbiter.html) | External Verilog simulator |

### PicoRV32 RISC-V soft processor

[The testbench](examples/picorv32_tb.v) connects the core's native memory interface to a tiny instruction ROM and checks that the processor stores 42 at address `0x100`. It uses Icarus Verilog for clocked RTL simulation. AEDA16 maps only combinational logic. Get `picorv32.v` from the upstream ISC-licensed project. [PicoRV32 RTL and documentation](https://github.com/YosysHQ/picorv32)

With Git and Icarus Verilog installed, run the following commands from the AEDA repository root.

```
git clone https://github.com/YosysHQ/picorv32.git picorv32
iverilog -g2012 -s picorv32_tb -o picorv32-sim picorv32/picorv32.v examples/picorv32_tb.v
vvp picorv32-sim
```

Expected output is `PASS: PicoRV32 stored 42 at address 0x100`.

## Sequential RTL simulation and synthesis

Use `rtl sim` for clocked logic, memories, vectors and designs that span multiple Verilog or supported SystemVerilog modules. Put `iverilog` and `vvp` on PATH. Name the testbench as TOP and list its source files and dependencies. The testbench supplies clocks, reset, stimulus, checks and a stopping condition. The tools run from your current directory, so relative testbench data and waveform paths resolve there. The compiled image is kept in the new output directory. A compile or launch error exits 2, and a simulator failure exits 1. For features or flags beyond this workflow, use the applicable simulator directly. [Icarus Verilog command-line options](https://steveicarus.github.io/iverilog/usage/command_line_flags.html)

Run the memory examples from the repository root. The testbench reads the combinational ROM, writes and reads all four addresses in the parameterized synchronous RAM, and tests that a simultaneous read and write to the same address returns the old word.

```text
cargo run -- rtl sim memories_tb memory-run examples/asic_world_memories.v examples/memories_tb.v
cargo run -- rtl synth examples/memory_synth.ys
```

`rtl synth` runs the specified script with `yosys` on PATH, using your current directory for relative paths. The sample synthesizes the RAM and checks the resulting logic. Scripts can select a supported FPGA target, preserve supported memory primitives, or write a netlist. Place and route and hardware programming depend on the target toolchain. [Yosys command reference](https://yosyshq.readthedocs.io/projects/yosys/en/latest/cmd/index.html)

## Partial reconfiguration

### AEDA16 soft regions

`pr export` supplies the existing AEDA16 RTL and an independently loadable `aeda16_region` wrapper. Each region accepts a complete 96-byte AEDA16 image while other regions and surrounding sequential logic keep running. The image configures 16 combinational LUTs. A region has eight input pins and sixteen observable cells. Compare the two `pins.txt` files before swapping images so the surrounding logic keeps the intended input and output mapping.

1. Assert synchronous `reset` at startup. An inactive region drives zero.
2. Pulse `start` to begin or restart staging. Send exactly 768 bits with `shift` high on rising clock edges, byte order first and least significant bit first within each byte. The active image continues evaluating during staging.
3. After `ready` rises, pulse `commit` without `start` or `shift` to activate the staged image on that edge. An early commit has no effect. Keep consumers synchronous and allow the LUT network to settle after the commit edge.

Run the two-region example with Icarus Verilog. It loads two identical muxes, replaces one with an inverted mux, and checks that the other region and a static counter keep running.

```text
cargo run -- export examples/asic_world_mux.v pr-mux
cargo run -- export examples/asic_world_mux_inverted.v pr-inverted
cargo run -- pr hex pr-mux/fabric.bin pr-mux.hex
cargo run -- pr hex pr-inverted/fabric.bin pr-inverted.hex
cargo run -- pr export pr-shell
cargo run -- rtl sim reconfigure_tb pr-run pr-shell/fabric.v pr-shell/regions.v examples/reconfigure_tb.v
```

`pr hex` validates the AEDA16 image and creates a byte-per-line file for Verilog's `$readmemh`. Use validated images when driving the hardware interface.

### Physical FPGA partial reconfiguration

The [Arty A7-100 Vivado example](examples/vivado_dfx/README.md) starts from RTL and constraints. Its batch build generates a full image and two partial images for clocked up/down counters. Follow the JTAG procedure to swap either counter while the static heartbeat keeps running.

For AMD devices that support Dynamic Function eXchange (DFX), use Vivado to define the reconfigurable partition and its fixed interface, constrain its Pblock, and route a baseline configuration. Lock and reuse that static implementation when routing the replacement. Then run the included Tcl script with both full routed checkpoints and the hierarchical partition instance. It verifies checkpoint compatibility and emits a full baseline bitstream plus baseline and replacement partial bitstreams for the selected partition. Use the device-specific programming and decoupling flow when switching configurations. [AMD Dynamic Function eXchange guide](https://docs.amd.com/r/2026.1-English/ug909-vivado-partial-reconfiguration/Introduction)

```text
vivado -mode batch -source examples/dfx_bitstreams.tcl -tclargs baseline.dcp update.dcp u_region dfx-output
```
