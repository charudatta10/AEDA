`timescale 1ns/1ps

module memories_tb;
    reg clk = 0;
    always #5 clk = ~clk;

    reg write_enable = 0;
    reg [1:0] write_address = 0, read_address = 0;
    reg [7:0] write_data = 0;
    wire [7:0] ram_data, rom_data;
    integer address;

    example_rom rom(read_address, rom_data);
    example_ram ram(clk, write_enable, write_address, read_address, write_data, ram_data);

    initial begin
        @(negedge clk);
        for (address = 0; address < 4; address = address + 1) begin
            write_address = address[1:0];
            write_data = 8'ha0 + address[7:0];
            write_enable = 1;
            @(negedge clk);
        end
        write_enable = 0;
        for (address = 0; address < 4; address = address + 1) begin
            read_address = address[1:0];
            @(negedge clk);
            if (ram_data !== (8'ha0 + address[7:0]))
                $fatal(1, "RAM readback failed at address %0d", address);
            if (rom_data !== (8'h12 + address[7:0] * 8'h22))
                $fatal(1, "ROM readback failed at address %0d", address);
        end

        write_address = read_address;
        write_enable = 1;
        write_data = 8'hff;
        @(negedge clk);
        if (ram_data !== 8'ha3)
            $fatal(1, "A simultaneous read/write should return the previous word");
        write_enable = 0;
        @(negedge clk);
        if (ram_data !== 8'hff)
            $fatal(1, "Updated word was not retained");
        $display("PASS: ROM and synchronous RAM");
        $finish;
    end
endmodule
