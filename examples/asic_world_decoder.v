// AEDA adaptation of the logic covered by ASIC World.
// https://www.asic-world.com/examples/verilog/decoder_encoder.html
module asic_world_decoder(input a0, input a1, output y0, output y1,
                          output y2, output y3);
assign y0 = ~a1 & ~a0;
assign y1 = ~a1 & a0;
assign y2 = a1 & ~a0;
assign y3 = a1 & a0;
endmodule
