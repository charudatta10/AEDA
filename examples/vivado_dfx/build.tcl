# Run in Vivado batch mode: -tclargs NEW_OUTPUT_DIRECTORY ?PART?
if {$argc < 1 || $argc > 2} {
    error "Expected NEW_OUTPUT_DIRECTORY and optional Arty A7-100 part"
}
set output [file normalize [lindex $argv 0]]
set part xc7a100tcsg324-1
if {$argc == 2} {
    set part [lindex $argv 1]
}
if {$part ni {xc7a100tcsg324-1 xc7a100ticsg324-1L}} {
    error "Expected an Arty A7-100 part (xc7a100tcsg324-1 or xc7a100ticsg324-1L)"
}
if {[file exists $output]} {
    error "Choose a new output directory: $output"
}
set source_dir [file dirname [file normalize [info script]]]
source [file join $source_dir write_bitstreams.tcl]
file mkdir $output

proc synthesize_counter {part source checkpoint} {
    create_project -in_memory -part $part
    read_verilog $source
    synth_design -top counter_partition -part $part -mode out_of_context
    write_checkpoint $checkpoint
    close_project
}

proc link_configuration {part static_checkpoint rm_checkpoint} {
    create_project -in_memory -part $part
    add_files [list $static_checkpoint $rm_checkpoint]
    set_property SCOPED_TO_CELLS {u_region} [get_files $rm_checkpoint]
    link_design -mode default -part $part -top dfx_top -reconfig_partitions {u_region}
}

proc implement_configuration {output name} {
    opt_design
    place_design
    route_design
    report_drc -file [file join $output ${name}_drc.rpt]
    report_route_status -file [file join $output ${name}_route.rpt]
    report_timing_summary -file [file join $output ${name}_timing.rpt]
    foreach delay_type {max min} {
        set worst [get_timing_paths -delay_type $delay_type -max_paths 1]
        if {[llength $worst] == 0 || [get_property SLACK $worst] < 0} {
            error "$name has missing or failing $delay_type timing paths"
        }
    }
    set checkpoint [file join $output ${name}_routed.dcp]
    write_checkpoint $checkpoint
    return $checkpoint
}

set static_synth [file join $output static_synth.dcp]
set up_synth [file join $output up_synth.dcp]
set down_synth [file join $output down_synth.dcp]

create_project -in_memory -part $part
read_verilog [list [file join $source_dir static_top.v] [file join $source_dir counter_stub.v]]
synth_design -top dfx_top -part $part -flatten_hierarchy none
write_checkpoint $static_synth
close_project
synthesize_counter $part [file join $source_dir count_up.v] $up_synth
synthesize_counter $part [file join $source_dir count_down.v] $down_synth

link_configuration $part $static_synth $up_synth
read_xdc [file join $source_dir arty_a7_100.xdc]
source [file join $source_dir partition.tcl]
set up_routed [implement_configuration $output up]

# Retain the implemented static shell and its partition pins for every swap.
update_design -cell u_region -black_box
lock_design -level routing
set static_routed [file join $output static_routed.dcp]
write_checkpoint $static_routed
close_project

link_configuration $part $static_routed $down_synth
set down_routed [implement_configuration $output down]
close_project

emit_dfx_bitstreams $up_routed $down_routed u_region [file join $output bitstreams]
