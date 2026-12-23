proc emit_dfx_bitstreams {baseline update partition output} {
    foreach checkpoint [list $baseline $update] {
        if {![file isfile $checkpoint]} {
            error "Checkpoint does not exist: $checkpoint"
        }
    }
    if {[file exists $output]} {
        error "Choose a new output directory: $output"
    }

    file mkdir $output
    pr_verify -full_check -file [file join $output pr_verify.rpt] \
        [file normalize $baseline] [file normalize $update]

    open_checkpoint $baseline
    write_bitstream -no_partial_bitfile [file join $output baseline.bit]
    write_bitstream -cell $partition [file join $output baseline_partial.bit]
    close_design

    open_checkpoint $update
    write_bitstream -cell $partition [file join $output update_partial.bit]
    close_design
}
