// AEDA adaptation of the logic covered by ASIC World.
// https://www.asic-world.com/examples/verilog/parity_crc.html
// Append parity to the data bits to make the total number of ones even.
module asic_world_parity(input d0, input d1, input d2, input d3, output parity);
assign parity = d0 ^ d1 ^ d2 ^ d3;
endmodule
