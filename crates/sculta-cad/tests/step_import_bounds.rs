//! STEP import treats knot multiplicities as untrusted input.
//!
//! `B_SPLINE_SURFACE_WITH_KNOTS` carries knot multiplicities that are expanded
//! into a knot vector. Before the bound was added, a multiplicity of
//! `usize::MAX` overflowed the unchecked sum (panic in debug, wrap in release)
//! and a large-but-valid multiplicity drove a multi-GB allocation. This test
//! imports a crafted file whose U multiplicity sum does not fit in `usize` and
//! expects a normal error instead of a panic or an allocation.

use sculta_cad::import_step_bytes;

const STEP_OVERFLOWING_MULTIPLICITY: &str = r"ISO-10303-21;
HEADER;
FILE_DESCRIPTION((''),'2;1');
FILE_NAME('overflow.step','2026-01-01T00:00:00',(''),(''),'','','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));
ENDSEC;
DATA;
#1=CARTESIAN_POINT('',(0.,0.,0.));
#2=CARTESIAN_POINT('',(0.,1.,0.));
#3=CARTESIAN_POINT('',(1.,0.,0.));
#4=CARTESIAN_POINT('',(1.,1.,0.));
#5=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#1,#2),(#3,#4)),.UNSPECIFIED.,.F.,.F.,.F.,(18446744073709551615,1),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);
ENDSEC;
END-ISO-10303-21;
";

#[test]
fn step_import_rejects_a_knot_multiplicity_sum_that_overflows() {
    let err = import_step_bytes(STEP_OVERFLOWING_MULTIPLICITY.as_bytes())
        .expect_err("an overflowing knot multiplicity must not be imported");
    assert!(
        err.to_string().contains("no importable solids or surfaces"),
        "unexpected error: {err}"
    );
}
