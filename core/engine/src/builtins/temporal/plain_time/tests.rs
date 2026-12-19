use indoc::indoc;

use crate::{JsNativeErrorKind, TestAction, run_test_actions};

#[test]
fn with_overflow_reject_throws_on_negative_components() {
    // Temporal Builtin tests.
    run_test_actions([
        TestAction::run(indoc! {"
            let plain = new Temporal.PlainTime();
            let options = {overflow: 'reject'};
        "}),
        TestAction::assert_native_error(
            "plain.with({hour: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'hour' not in 0..23: -1",
        ),
        TestAction::assert_native_error(
            "plain.with({minute: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'minute' not in 0..59: -1",
        ),
        TestAction::assert_native_error(
            "plain.with({second: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'second' not in 0..59: -1",
        ),
        TestAction::assert_native_error(
            "plain.with({millisecond: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'millisecond' not in 0..999: -1",
        ),
        TestAction::assert_native_error(
            "plain.with({microsecond: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'microsecond' not in 0..999: -1",
        ),
        TestAction::assert_native_error(
            "plain.with({nanosecond: -1}, options)",
            JsNativeErrorKind::Range,
            "time value 'nanosecond' not in 0..999: -1",
        ),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn plain_time_locale_formatting() {
    run_test_actions([
        TestAction::run(indoc! {"
            const time = new Temporal.PlainTime(15, 4, 5, 678, 901, 234);
            const options = { timeZone: 'Pacific/Apia' };
            const dtf = new Intl.DateTimeFormat('de-DE', options);
        "}),
        TestAction::assert_eq(
            "time.toLocaleString('de-DE', options)",
            crate::js_string!("15:04:05"),
        ),
        TestAction::assert_eq(
            "time.toLocaleString('en-US', { hour12: false, timeZone: 'UTC' })",
            crate::js_string!("15:04:05"),
        ),
        TestAction::assert_eq("dtf.format(time)", crate::js_string!("15:04:05")),
        TestAction::assert_eq(
            "dtf.formatToParts(time).map(p => p.type).join(',')",
            crate::js_string!("hour,literal,minute,literal,second"),
        ),
        TestAction::assert_eq(
            "time.toLocaleString('de-DE', { timeStyle: 'short' })",
            crate::js_string!("15:04"),
        ),
        TestAction::assert_eq(
            "new Intl.DateTimeFormat('de-DE', { year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', timeZoneName: 'short' }).format(time)",
            crate::js_string!("15:04"),
        ),
        TestAction::assert_eq(
            "new Intl.DateTimeFormat('de-DE', { hour: 'numeric', minute: 'numeric', second: 'numeric', fractionalSecondDigits: 3 }).format(time)",
            crate::js_string!("15:04:05,678"),
        ),
    ]);
}
