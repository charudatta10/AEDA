# Arty A7-100 Vivado DFX example

Build a full bitstream from RTL, then swap a clocked 3-bit up-counter for a down-counter in the same reconfigurable partition. The static divider keeps counting with its original phase. It supplies a heartbeat on the first individual user LED and a step pulse every 0.67 seconds. The other three LEDs show the partition count. Slide switch SW0 controls isolation and synchronous reset for the partition.

## Build

Use Vivado with Arty A7-100 device support and DFX enabled. The default target is `xc7a100tcsg324-1`. If your board uses the industrial `-1L` part, pass `xc7a100ticsg324-1L` as a second argument after the output directory. The XDC uses the Arty A7-100 Rev. D/E pinout. [Digilent master constraints](https://github.com/Digilent/digilent-xdc/blob/master/Arty-A7-100-Master.xdc)

From the AEDA repository root, run the build with a new output directory.

```text
vivado -mode batch -source examples/vivado_dfx/build.tcl -tclargs dfx-build
```

The script synthesizes the static shell with a black-box boundary and synthesizes each counter separately. It links and routes the up-counter configuration, removes the RM, and locks the remaining static placement and routing. It then links and routes the down-counter against that locked checkpoint. The Pblock uses slice columns in clock region X1Y1 with Vivado snapping enabled. Board I/O and the 100 MHz clock are constrained in `arty_a7_100.xdc`. [AMD 7 Series DFX implementation flow](https://docs.amd.com/r/en-US/ug947-vivado-partial-reconfiguration-tutorial/Step-7-Implementing-the-Second-Configuration)

The build writes routed checkpoints and DRC, route and timing reports. It stops on a Vivado error or a missing or failing setup or hold path. After `pr_verify` confirms the two routed designs are compatible, the bitstream script writes these files under `dfx-build/bitstreams/`.

| File | Purpose |
| --- | --- |
| `baseline.bit` | Initial full-device image with the up-counter |
| `update_partial.bit` | Replace the up-counter with the down-counter |
| `baseline_partial.bit` | Swap back to the up-counter |
| `pr_verify.rpt` | Compatibility report for the two routed configurations |

## Swap the modules on the board

1. Connect the board over USB JTAG and open the Arty A7-100 device in Vivado Hardware Manager. Set **SW0 high** and program `baseline.bit` with **Program Device**.
2. Set **SW0 low**. The first individual LED blinks and the three count LEDs show `000, 001, 010, …, 111`, wrapping to zero. The LED nearest the heartbeat LED carries the count's least significant bit.
3. Set **SW0 high** and confirm the three count LEDs go dark while the heartbeat continues. Leave SW0 high and program `update_partial.bit` through **Program Device** on the same FPGA. The static divider continues while the partition is isolated. Keep SW0 high until programming completes so the replacement counter sees synchronous reset.
4. Set **SW0 low**. The count now runs `000, 111, 110, …, 001`. To swap back, repeat the isolation sequence with `baseline_partial.bit`. Keep the board powered and use images from the same build for both swaps. [AMD JTAG partial reconfiguration procedure](https://docs.amd.com/r/en-US/ug947-vivado-partial-reconfiguration-tutorial/Step-10-Partially-Reconfiguring-the-FPGA)

## RTL checks

Each counter uses the same partition module name and port interface. Compile one variant per simulation. The testbench checks count direction and wraparound, forces undefined partition data during isolation, checks reset on release, and verifies the heartbeat phase every cycle. Vivado `pr_verify` and the JTAG procedure cover the physical swap.

```text
cargo run -- rtl sim dfx_up_tb dfx-up-sim examples/vivado_dfx/static_top.v examples/vivado_dfx/count_up.v examples/vivado_dfx/dfx_tb.v
cargo run -- rtl sim dfx_down_tb dfx-down-sim examples/vivado_dfx/static_top.v examples/vivado_dfx/count_down.v examples/vivado_dfx/dfx_tb.v
```
