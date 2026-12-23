`timescale 1ns/1ps

module dfx_top #(
    parameter DIVIDER_BITS = 26
) (
    input clk100,
    input isolate_switch,
    output [3:0] led
);
    reg [DIVIDER_BITS-1:0] divider = 0;
    (* ASYNC_REG = "TRUE" *) reg [1:0] switch_sync = 2'b11;
    wire isolate = switch_sync[1];
    wire step = &divider;
    wire [2:0] region_count;

    always @(posedge clk100) begin
        divider <= divider + 1'b1;
        switch_sync <= {switch_sync[0], isolate_switch};
    end

    counter_partition u_region (
        .clk(clk100),
        .reset(isolate),
        .step(step),
        .count(region_count)
    );

    assign led[0] = divider[DIVIDER_BITS-1];
    assign led[3:1] = isolate ? 3'b000 : region_count;
endmodule
