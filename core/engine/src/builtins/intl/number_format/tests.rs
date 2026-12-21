use crate::builtins::intl::number_format::RoundingIncrement;
use fixed_decimal::RoundingIncrement::*;

#[cfg(feature = "intl_bundled")]
#[test]
fn scientific_and_engineering_notation() {
    use crate::{TestAction, js_string, run_test_actions};

    run_test_actions([
        TestAction::run(indoc::indoc! {"
            const scientific = new Intl.NumberFormat('de-DE', { notation: 'scientific' });
            const engineering = new Intl.NumberFormat('en-US', { notation: 'engineering' });
            function parts(formatter, value) {
                return formatter.formatToParts(value).map(p => p.type + '=' + p.value).join('|');
            }
        "}),
        TestAction::assert_eq("scientific.format(543211.1)", js_string!("5,432E5")),
        TestAction::assert_eq("engineering.format(543211.1)", js_string!("543.211E3")),
        TestAction::assert_eq("engineering.format(0.000345)", js_string!("345E-6")),
        TestAction::assert_eq("scientific.format(-0)", js_string!("-0E0")),
        TestAction::assert_eq("scientific.format(9.9999)", js_string!("1E1")),
        TestAction::assert_eq("engineering.format(999.9999)", js_string!("1E3")),
        TestAction::assert_eq("scientific.format(10n ** 1000n)", js_string!("1E1000")),
        TestAction::assert_eq(
            "parts(scientific, -0.0345)",
            js_string!(
                "minusSign=-|integer=3|decimal=,|fraction=45|exponentSeparator=E|exponentMinusSign=-|exponentInteger=2"
            ),
        ),
        TestAction::assert_eq(
            "parts(engineering, 543000n)",
            js_string!("integer=543|exponentSeparator=E|exponentInteger=3"),
        ),
        TestAction::assert_eq(
            "parts(engineering, -Infinity)",
            js_string!("minusSign=-|infinity=∞"),
        ),
        TestAction::assert_eq("parts(scientific, NaN)", js_string!("nan=NaN")),
        TestAction::assert_eq(
            indoc::indoc! {"
                new Intl.NumberFormat('en-US', {
                    notation: 'engineering', signDisplay: 'always',
                    minimumFractionDigits: 2, maximumFractionDigits: 2
                }).format('0.000999999')
            "},
            js_string!("+1.00E-3"),
        ),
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
