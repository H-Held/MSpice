#!/bin/sh
# LoHuWiKa#120: ngspice DC reference tables for the series resistance tests
# (crates/lohuwika-spice/tests/series_resistance.rs).
# Run in this folder: sh gen_ngspice.sh (needs ngspice on the PATH).
# The `.tran` line of each netlist becomes `.dc` sweeps of the source that the
# transient ramps (fine steps where the curve bends); the table holds the swept
# value and the compared columns. ngspice keeps the internal nodes
# (d1#internal, q1#base, ...) out of its output, so only netlist nets and
# source currents are compared. Tight tolerances: with the default reltol
# (1e-3 of 40 V) ngspice stops 0.3 V off the breakdown curve.
set -e
ref() { # netlist, vectors, output, dc sweeps ...
    net=$1 vecs=$2 out=$3
    shift 3
    echo "# ngspice $(ngspice -v | sed -n 's/.*ngspice-\([0-9]*\).*/\1/p'), $net, .dc $*" > "$out"
    first=1
    for sweep in "$@"; do
        sed "s|^\.tran.*|.options reltol=1e-7 vntol=1e-12 abstol=1e-15\n.dc $sweep|; s|pwl([^)]*)|0|" "$net" > ref.tmp.cir
        sed -i "s|^\.end\$|.control\nrun\nset wr_singlescale\nset wr_vecnames\noption numdgt=10\nwrdata ref.tmp.txt $vecs\n.endc\n.end|" ref.tmp.cir
        ngspice -b ref.tmp.cir > /dev/null
        if [ $first = 1 ]; then cat ref.tmp.txt; else tail -n +3 ref.tmp.txt; fi >> "$out"
        first=0
    done
    rm -f ref.tmp.cir ref.tmp.txt
}
ref diode_rs.cir "v(a) v(m)" diode_rs.ngspice.txt "i1 1m 10m 50u" "i1 10m 3 1m"
ref bjt_rb_re_rc.cir "i(vce) v(b) i(vcp) v(bp)" bjt_rb_re_rc.ngspice.txt "vce 0 0.1 100u" "vce 0.1 2 1m"
