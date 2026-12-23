module aeda16(input clk, input load, input serial_in, input [7:0] pins, output [15:0] cells);
  reg [767:0] config_bits;
  always @(posedge clk)
    if (load) config_bits <= {serial_in,config_bits[767:1]};
  aeda16_logic logic_cells(config_bits, pins, cells);
endmodule

module aeda16_logic(input [767:0] config_bits, input [7:0] pins, output [15:0] cells);
  genvar i;
  generate for (i=0; i<16; i=i+1) begin: lut
    wire [47:0] cfg = config_bits[48*i +: 48];
    wire [15:0] truth = cfg[47:32];
    wire [23:0] sources;
    if (i==0) assign sources = {16'b0,pins};
    else assign sources = {{(16-i){1'b0}},cells[i-1:0],pins};
    wire [3:0] addr = {sources[cfg[28:24]],sources[cfg[20:16]],sources[cfg[12:8]],sources[cfg[4:0]]};
    assign cells[i] = truth[addr];
  end endgenerate
endmodule
