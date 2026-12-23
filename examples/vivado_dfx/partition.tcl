# Use twelve interior slice columns in one clock region. The exact slice
# range is derived from the part database and is saved in the checkpoints.
set region_sites [get_sites -of_objects [get_clock_regions X1Y1] -filter {NAME =~ SLICE_*}]
set columns {}
set rows {}
foreach site $region_sites {
    if {[regexp {^SLICE_X([0-9]+)Y([0-9]+)$} [get_property NAME $site] -> x y]} {
        lappend columns $x
        lappend rows $y
    }
}
set columns [lsort -integer -unique $columns]
set rows [lsort -integer -unique $rows]
if {[llength $columns] < 16 || [llength $rows] == 0} {
    error "Insufficient SLICE sites in X1Y1 for the Arty A7-100 partition"
}
set first [expr {([llength $columns] - 12) / 2}]
set x0 [lindex $columns $first]
set x1 [lindex $columns [expr {$first + 11}]]
set y0 [lindex $rows 0]
set y1 [lindex $rows end]
set slice_range SLICE_X${x0}Y${y0}:SLICE_X${x1}Y${y1}
puts "u_region Pblock slice range: $slice_range"

set partition [get_cells u_region]
set pblock [create_pblock pblock_counter]
add_cells_to_pblock $pblock $partition
resize_pblock $pblock -add $slice_range
set_property SNAPPING_MODE ON $pblock
