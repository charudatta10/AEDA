`timescale 1ns/1ps

module reconfigure_tb;
    reg clk = 0;
    always #5 clk = ~clk;
    reg reset = 1;
    reg [1:0] start = 0, shift = 0, commit = 0;
    reg serial_in = 0;
    wire [1:0] ready, active;
    wire [15:0] cells0, cells1;
    reg [7:0] pins = 8'h01;
    reg [7:0] mux_image [0:95], inverted_image [0:95];
    integer ticks;
    integer before_reload;

    aeda16_region region0(clk, reset, start[0], shift[0], serial_in,
                          commit[0], ready[0], active[0], pins, cells0);
    aeda16_region region1(clk, reset, start[1], shift[1], serial_in,
                          commit[1], ready[1], active[1], pins, cells1);

    always @(posedge clk) begin
        if (reset)
            ticks <= 0;
        else
            ticks <= ticks + 1;
    end

    task begin_load(input [1:0] target);
        begin
            start = target;
            @(negedge clk);
            start = 0;
        end
    endtask

    task send_image(input [1:0] target, input invert);
        integer i;
        begin
            shift = target;
            for (i = 0; i < 768; i = i + 1) begin
                serial_in = invert ? inverted_image[i/8][i%8] : mux_image[i/8][i%8];
                @(negedge clk);
                if (active == 2'b11 && {cells1, cells0} !== {16'd1, 16'd1})
                    $fatal(1, "Active outputs changed during staging");
            end
            shift = 0;
        end
    endtask

    task apply_image(input [1:0] target);
        begin
            commit = target;
            @(negedge clk);
            commit = 0;
        end
    endtask

    initial begin
        $readmemh("pr-mux.hex", mux_image);
        $readmemh("pr-inverted.hex", inverted_image);
        @(negedge clk);
        reset = 0;
        if (active !== 0 || {cells1, cells0} !== 0)
            $fatal(1, "Unconfigured regions must drive zero");

        begin_load(2'b11);
        apply_image(2'b11);
        if (active !== 0)
            $fatal(1, "Incomplete configuration was committed");
        send_image(2'b11, 0);
        if (ready !== 2'b11)
            $fatal(1, "Full configurations must be ready");
        apply_image(2'b11);
        if (active !== 2'b11 || {cells1, cells0} !== {16'd1, 16'd1})
            $fatal(1, "Initial configuration failed");

        before_reload = ticks;
        begin_load(2'b01);
        send_image(2'b01, 1);
        if (ready !== 2'b01 || ticks - before_reload != 769)
            $fatal(1, "Reload disturbed the other region or static counter");
        apply_image(2'b01);
        if (ready !== 0 || active !== 2'b11 || {cells1, cells0} !== {16'd1, 16'd0})
            $fatal(1, "Only region zero should change on commit");
        pins = 8'h05;
        @(negedge clk);
        if ({cells1, cells0} !== {16'd0, 16'd1})
            $fatal(1, "Reconfigured and static regions must both respond to inputs");
        $display("PASS: partial reconfiguration with live neighboring region and counter");
        $finish;
    end
endmodule
