// AEDA adaptation of the logic covered by ASIC World.
// https://www.asic-world.com/examples/verilog/decoder_encoder.html
// The highest asserted input wins. valid is low when all inputs are low.
module asic_world_encoder(input d0, input d1, input d2, input d3,
                          output code0, output code1, output valid);
assign code0 = d3 | (~d2 & d1);
assign code1 = d3 | d2;
assign valid = d3 | d2 | d1 | d0;
endmodule
