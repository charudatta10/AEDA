// Adapted from ASIC World's 2:1 mux example.
// https://www.asic-world.com/examples/verilog/mux_gates.html
module asic_world_mux(input d0, input d1, input sel, output y);
assign y = (d0 & ~sel) | (d1 & sel);
endmodule
