use crate::builtins::intl::number_format::RoundingIncrement;
use fixed_decimal::RoundingIncrement::*;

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

#[cfg(feature = "intl_bundled")]
#[test]
fn format_unit() {
    use crate::{TestAction, js_string, run_test_actions};

    run_test_actions([
        TestAction::run(indoc::indoc! {"
            const options = { style: 'unit', unit: 'kilometer-per-hour', unitDisplay: 'long' };
            const en = new Intl.NumberFormat('en-US', options);
            const ko = new Intl.NumberFormat('ko-KR', options);
        "}),
        TestAction::assert_eq("en.format(1.0001)", js_string!("1 kilometer per hour")),
        TestAction::assert_eq("en.format(-2)", js_string!("-2 kilometers per hour")),
        TestAction::assert_eq("ko.format(-0)", js_string!("시속 -0킬로미터")),
        TestAction::assert_eq(
            "ko.formatToParts(-0).map(p => p.type + '=' + p.value).join('|')",
            js_string!("unit=시속|literal= |minusSign=-|integer=0|unit=킬로미터"),
        ),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn percent_style_and_unit() {
    use crate::{TestAction, js_string, run_test_actions};

    run_test_actions([
        TestAction::run(indoc::indoc! {"
            const style = new Intl.NumberFormat('en', { style: 'percent' });
            const unit = new Intl.NumberFormat('en', { style: 'unit', unit: 'percent' });
        "}),
        TestAction::assert_eq("style.format(0.125)", js_string!("13%")),
        TestAction::assert_eq("unit.format(0.125)", js_string!("0.125%")),
        TestAction::assert_eq(
            "style.formatToParts(123).map(p => p.type).join(',')",
            js_string!("integer,group,integer,percentSign"),
        ),
        TestAction::assert_eq("unit.formatToParts(123).at(-1).type", js_string!("unit")),
    ]);
}
