# Implementation plan

1. Specify the file format, examples, engineering assumptions and exit codes in README.md.
2. Write black-box integration tests before production code. Exercise all directives, numerical results, drawings, design violations, invalid inputs and file failures through the binary.
3. Build a strict parser and independent electrical, board, mask and logic evaluators. Share schematic pin data with the board checker.
4. Render scalable diagrams and results in one offline HTML file. Ship a combined example.
5. Format, run tests and Clippy, build the release executable and inspect the example output. Keep fabrication and device programming outside this version.

## v0.2

1. Specify the editor, file exports, MOS model and AEDA16 interface.
2. Add end-to-end regression cases before implementation. Cover GUI requests, manufacturing coordinates, malformed HDL, MOS regions, binary mapping, simulation and failed exports.
3. Share parsing and analysis between CLI and browser. Extend nodal analysis, implement scalar HDL synthesis, soft FPGA configuration and manufacturing writers.
4. Embed the editor and example. Bind to loopback and validate browser requests. Verify debug and release workflows with the GNU Windows toolchain.
