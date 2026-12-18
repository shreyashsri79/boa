use crate::builtins::intl::number_format::RoundingIncrement;
use fixed_decimal::RoundingIncrement::*;

#[cfg(feature = "intl_bundled")]
#[test]
fn format_range() {
    use crate::{TestAction, run_test_actions};

    run_test_actions([
        TestAction::run("const nf = new Intl.NumberFormat('en-US', { maximumFractionDigits: 0 });"),
        TestAction::assert("nf.formatRange(5n, 3n) === '5–3'"),
        TestAction::assert(
            "nf.formatRange('9007199254740992', '9007199254740993') === '9,007,199,254,740,992–9,007,199,254,740,993'",
        ),
        TestAction::assert("nf.formatRange(2.9, 3.1) === '~3'"),
        TestAction::run("const parts = nf.formatRangeToParts(2.9, 3.1);"),
        TestAction::assert("parts.every(p => p.source === 'shared')"),
        TestAction::assert("parts.map(p => p.type).join() === 'approximatelySign,integer'"),
        TestAction::run("const range = nf.formatRangeToParts(1234, Infinity);"),
        TestAction::assert(
            "range.map(p => p.type).join() === 'integer,group,integer,literal,infinity'",
        ),
        TestAction::assert(
            "range.map(p => p.source).join() === 'startRange,startRange,startRange,shared,endRange'",
        ),
        TestAction::assert("range.map(p => p.value).join('') === nf.formatRange(1234, Infinity)"),
        TestAction::assert_opaque_error("nf.formatRange(NaN, { valueOf() { throw 42; } })", 42),
    ]);
}

#[test]
fn u16_to_rounding_increment_sunny_day() {
    #[rustfmt::skip]
    let valid_cases: [(u16, RoundingIncrement); 15] = [
        // Singles
        (1, RoundingIncrement::from_parts(MultiplesOf1, 0).unwrap()),
        (2, RoundingIncrement::from_parts(MultiplesOf2, 0).unwrap()),
        (5, RoundingIncrement::from_parts(MultiplesOf5, 0).unwrap()),
        // Tens
        (10, RoundingIncrement::from_parts(MultiplesOf1, 1).unwrap()),
        (20, RoundingIncrement::from_parts(MultiplesOf2, 1).unwrap()),
        (25, RoundingIncrement::from_parts(MultiplesOf25, 0).unwrap()),
        (50, RoundingIncrement::from_parts(MultiplesOf5, 1).unwrap()),
        // Hundreds
        (100, RoundingIncrement::from_parts(MultiplesOf1, 2).unwrap()),
        (200, RoundingIncrement::from_parts(MultiplesOf2, 2).unwrap()),
        (250, RoundingIncrement::from_parts(MultiplesOf25, 1).unwrap()),
        (500, RoundingIncrement::from_parts(MultiplesOf5, 2).unwrap()),
        // Thousands
        (1000, RoundingIncrement::from_parts(MultiplesOf1, 3).unwrap()),
        (2000, RoundingIncrement::from_parts(MultiplesOf2, 3).unwrap()),
        (2500, RoundingIncrement::from_parts(MultiplesOf25, 2).unwrap()),
        (5000, RoundingIncrement::from_parts(MultiplesOf5, 3).unwrap()),
    ];

    for (num, increment) in valid_cases {
        assert_eq!(RoundingIncrement::from_u16(num), Some(increment));
    }
}

#[test]
fn u16_to_rounding_increment_rainy_day() {
    const INVALID_CASES: [u16; 9] = [0, 4, 6, 24, 10000, 65535, 7373, 140, 1500];

    for num in INVALID_CASES {
        assert!(RoundingIncrement::from_u16(num).is_none());
    }
}
