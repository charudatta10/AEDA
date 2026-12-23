// Same AEDA16 pin and cell mapping as asic_world_mux.v.
module asic_world_mux_inverted(input d0, input d1, input sel, output y);
assign y = ~((d0 & ~sel) | (d1 & sel));
endmodule
