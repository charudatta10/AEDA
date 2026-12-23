`timescale 1ns/1ps

module dfx_test #(parameter DOWN = 0);
    localparam DIVIDER_BITS = 3;
    reg clk = 0;
    reg isolate_switch = 1;
    wire [3:0] led;
    reg [DIVIDER_BITS-1:0] expected_divider = 0;
    reg [2:0] expected_count;
    integer step_number;

    dfx_top #(.DIVIDER_BITS(DIVIDER_BITS)) dut (
        .clk100(clk), .isolate_switch(isolate_switch), .led(led)
    );

    always #5 clk = ~clk;
    always @(posedge clk) begin
        expected_divider = expected_divider + 1'b1;
        #1;
        if (led[0] !== expected_divider[DIVIDER_BITS-1])
            $fatal(1, "Static heartbeat lost phase");
    end

    initial begin
        repeat (4) @(negedge clk);
        isolate_switch = 0;
        expected_count = 0;
        for (step_number = 0; step_number < 9; step_number = step_number + 1) begin
            @(negedge clk);
            while (expected_divider != 0)
                @(negedge clk);
            expected_count = DOWN ? expected_count - 1'b1 : expected_count + 1'b1;
            if (led[3:1] !== expected_count)
                $fatal(1, "Count mismatch: direction=%0d expected=%0d actual=%0d",
                       DOWN, expected_count, led[3:1]);
        end

        isolate_switch = 1;
        repeat (3) @(negedge clk);
        // Model an undefined RM output during partial configuration.
        force dut.region_count = 3'bxxx;
        repeat (20) begin
            @(negedge clk);
            if (led[3:1] !== 3'b000)
                $fatal(1, "Isolation failed to clamp the partition output");
        end
        release dut.region_count;
        repeat (3) @(negedge clk);
        isolate_switch = 0;

        @(negedge clk);
        while (expected_divider != 0)
            @(negedge clk);
        expected_count = DOWN ? 3'd7 : 3'd1;
        if (led[3:1] !== expected_count)
            $fatal(1, "The counter did not restart from zero after isolation");
        $display("PASS: direction=%0d, isolation and continuous static heartbeat", DOWN);
        $finish;
    end

    initial begin
        #2000;
        $fatal(1, "Timed out");
    end
endmodule

module dfx_up_tb;
    dfx_test #(.DOWN(0)) test();
endmodule

module dfx_down_tb;
    dfx_test #(.DOWN(1)) test();
endmodule
