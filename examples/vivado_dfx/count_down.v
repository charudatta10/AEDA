`timescale 1ns/1ps

module counter_partition(
    input clk,
    input reset,
    input step,
    output reg [2:0] count = 3'b000
);
    always @(posedge clk) begin
        if (reset)
            count <= 3'b000;
        else if (step)
            count <= count - 1'b1;
    end
endmodule
