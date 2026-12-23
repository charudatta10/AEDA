// AEDA adaptation of the logic covered by ASIC World.
// https://www.asic-world.com/examples/verilog/gate.html
module asic_world_gates(input a, input b, output and_y, output nand_y,
                        output or_y, output nor_y, output xor_y,
                        output xnor_y, output not_a);
assign and_y = a & b;
assign nand_y = ~(a & b);
assign or_y = a | b;
assign nor_y = ~(a | b);
assign xor_y = a ^ b;
assign xnor_y = ~(a ^ b);
assign not_a = ~a;
endmodule
