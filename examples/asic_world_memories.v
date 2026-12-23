// AEDA examples for ASIC World's Verilog memory topic.
// https://www.asic-world.com/examples/verilog/memories.html
`timescale 1ns/1ps

module example_rom(input [1:0] address, output [7:0] data);
    function [7:0] lookup(input [1:0] index);
        case (index)
            2'd0: lookup = 8'h12;
            2'd1: lookup = 8'h34;
            2'd2: lookup = 8'h56;
            2'd3: lookup = 8'h78;
            default: lookup = 8'hxx;
        endcase
    endfunction

    assign data = lookup(address);
endmodule

module example_ram #(
    parameter ADDRESS_WIDTH = 2,
    parameter DATA_WIDTH = 8
) (
    input clk, input write_enable,
    input [ADDRESS_WIDTH-1:0] write_address, read_address,
    input [DATA_WIDTH-1:0] write_data,
    output reg [DATA_WIDTH-1:0] read_data
);
    reg [DATA_WIDTH-1:0] memory [0:(1 << ADDRESS_WIDTH)-1];

    // A simultaneous read and write to the same address returns the old word.
    always @(posedge clk) begin
        read_data <= memory[read_address];
        if (write_enable)
            memory[write_address] <= write_data;
    end
endmodule
