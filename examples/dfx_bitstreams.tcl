# Run in Vivado batch mode after implementing both full configurations.
if {$argc != 4} {
    error "Expected BASELINE.dcp UPDATE.dcp PARTITION_INSTANCE NEW_OUTPUT_DIRECTORY"
}
lassign $argv baseline update partition output
source [file join [file dirname [info script]] vivado_dfx write_bitstreams.tcl]
emit_dfx_bitstreams $baseline $update $partition $output
