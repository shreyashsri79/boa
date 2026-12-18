use crate::builtins::intl::number_format::RoundingIncrement;
use fixed_decimal::RoundingIncrement::*;

#[cfg(feature = "intl_bundled")]
#[test]
fn compact_format_to_parts() {
    use crate::{TestAction, js_string, run_test_actions};

    run_test_actions([
        TestAction::run(
            r#"
            function parts(locale, compactDisplay, value) {
                const nf = new Intl.NumberFormat(locale, { notation: "compact", compactDisplay });
                return nf.formatToParts(value).map(p => p.type + "=" + p.value).join("|");
            }
            "#,
        ),
        TestAction::assert_eq(
            "parts('en-US', 'short', -9876)",
            js_string!("minusSign=-|integer=9|decimal=.|fraction=9|compact=K"),
        ),
        TestAction::assert_eq(
            "parts('en-US', 'long', 999500)",
            js_string!("integer=1|literal= |compact=million"),
        ),
        TestAction::assert_eq(
            "parts('de-DE', 'short', 987654321)",
            js_string!("integer=988|literal=\u{a0}|compact=Mio."),
        ),
        TestAction::assert_eq(
            "parts('de-DE', 'short', 98765)",
            js_string!("integer=98|group=.|integer=765"),
        ),
        TestAction::assert_eq(
            "parts('en-US', 'long', -Infinity)",
            js_string!("minusSign=-|infinity=∞"),
        ),
        TestAction::assert_eq("parts('zh-TW', 'short', NaN)", js_string!("nan=非數值")),
    ]);
}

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
        TestAction::run("const compact = new Intl.NumberFormat('en-US', { notation: 'compact' });"),
        TestAction::assert("compact.formatRange(999500, 1000000) === '~1M'"),
        TestAction::assert(
            "compact.formatRangeToParts(1000, 2000).filter(p => p.type === 'compact').map(p => p.source).join() === 'startRange,endRange'",
        ),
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
        TestAction::assert_eq("en.format(Infinity)", js_string!("∞ kilometers per hour")),
        TestAction::assert_eq(
            "en.formatRange(2, 1)",
            js_string!("2–1 kilometers per hour"),
        ),
        TestAction::assert_eq("ko.format(-0)", js_string!("시속 -0킬로미터")),
        TestAction::assert_eq(
            "ko.formatToParts(-0).map(p => p.type + '=' + p.value).join('|')",
            js_string!("unit=시속|literal= |minusSign=-|integer=0|unit=킬로미터"),
        ),
        TestAction::assert_eq(
            "ko.formatRangeToParts(1, 2).map(p => p.source + '=' + p.value).join('|')",
            js_string!("shared=시속|shared= |startRange=1|shared=~|endRange=2|shared=킬로미터"),
        ),
        TestAction::assert_eq("ko.formatRange(1, 1)", js_string!("시속 ~1킬로미터")),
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
            const compact = new Intl.NumberFormat('en', { style: 'percent', notation: 'compact' });
        "}),
        TestAction::assert_eq("style.format(0.125)", js_string!("13%")),
        TestAction::assert_eq("unit.format(0.125)", js_string!("0.125%")),
        TestAction::assert_eq(
            "style.formatToParts(123).map(p => p.type).join(',')",
            js_string!("integer,group,integer,percentSign"),
        ),
        TestAction::assert_eq("unit.formatToParts(123).at(-1).type", js_string!("unit")),
        TestAction::assert_eq(
            "compact.formatToParts(10).map(p => p.type + '=' + p.value).join('|')",
            js_string!("integer=1|compact=K|percentSign=%"),
        ),
        TestAction::assert_eq("style.formatRange(0.1, 0.2)", js_string!("10% – 20%")),
        TestAction::assert_eq("style.formatRange(0.1, 0.101)", js_string!("~10%")),
    ]);
}
