`timescale 1ns/1ps

module picorv32_tb;
    reg clk = 0;
    reg resetn = 0;
    always #5 clk = ~clk;

    wire trap, mem_valid, mem_instr;
    wire [31:0] mem_addr, mem_wdata;
    wire [3:0] mem_wstrb;
    reg [31:0] mem_rdata;
    wire mem_ready = resetn && mem_valid;

    picorv32 #(
        .PROGADDR_RESET(32'h0)
    ) core (
        .clk(clk), .resetn(resetn), .trap(trap),
        .mem_valid(mem_valid), .mem_instr(mem_instr), .mem_ready(mem_ready),
        .mem_addr(mem_addr), .mem_wdata(mem_wdata), .mem_wstrb(mem_wstrb),
        .mem_rdata(mem_rdata),
        .pcpi_wr(1'b0), .pcpi_rd(32'b0), .pcpi_wait(1'b0), .pcpi_ready(1'b0),
        .irq(32'b0)
    );

    always @* begin
        case (mem_addr)
            32'h0: mem_rdata = 32'h02a00293; // addi x5, x0, 42
            32'h4: mem_rdata = 32'h10502023; // sw x5, 256(x0)
            32'h8: mem_rdata = 32'h0000006f; // jal x0, 0
            default: mem_rdata = 32'h00000000;
        endcase
    end

    always @(posedge clk) begin
        if (resetn && trap)
            $fatal(1, "Processor trapped before the result store");
        if (mem_ready && !mem_instr && mem_wstrb != 0) begin
            if (mem_addr !== 32'h100 || mem_wstrb !== 4'b1111 || mem_wdata !== 32'd42)
                $fatal(1, "Unexpected store: address=%h data=%h strobe=%b",
                       mem_addr, mem_wdata, mem_wstrb);
            $display("PASS: PicoRV32 stored 42 at address 0x100");
            $finish;
        end
    end

    initial begin
        repeat (4) @(negedge clk);
        resetn = 1;
        repeat (200) @(negedge clk);
        $fatal(1, "Timed out waiting for the result store");
    end
endmodule
