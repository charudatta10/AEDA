// Instantiate one module per independently reconfigurable region.
module aeda16_region(
    input clk, input reset,
    input start, input shift, input serial_in, input commit,
    output ready, output reg active,
    input [7:0] pins, output [15:0] cells
);
    reg [767:0] staged_config, active_config;
    reg [9:0] received;
    reg loading;
    wire [15:0] evaluated;

    assign ready = loading && received == 10'd768;
    assign cells = active ? evaluated : 16'b0;
    aeda16_logic logic_cells(active_config, pins, evaluated);

    always @(posedge clk) begin
        if (reset) begin
            active <= 0;
            loading <= 0;
            received <= 0;
        end else if (start) begin
            loading <= 1;
            received <= 0;
        end else if (commit && ready) begin
            active_config <= staged_config;
            active <= 1;
            loading <= 0;
        end else if (shift && loading && !ready) begin
            staged_config <= {serial_in, staged_config[767:1]};
            received <= received + 1'b1;
        end
    end
endmodule
