use indoc::indoc;

use crate::{JsNativeErrorKind, TestAction, js_string, run_test_actions};

// Intl.DateTimeFormat tests

#[cfg(feature = "intl_bundled")]
#[test]
fn dtf_basic() {
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2020, 11, 20, 3, 23, 16, 738));

            let formatter = new Intl.DateTimeFormat('en-US');
            let result = formatter.format(date);
        "}),
        TestAction::assert_eq("result === '12/20/20'", true),
    ]);
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2020, 11, 20, 3, 23, 16, 738));

            let formatter = new Intl.DateTimeFormat('en-US', { dateStyle: 'full' });
            let result = formatter.format(date);
        "}),
        TestAction::assert_eq("result === 'Sunday, December 20, 2020'", true),
    ]);
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2020, 11, 20, 3, 23, 16, 738));

            let formatter = new Intl.DateTimeFormat('en-GB');
            let result = formatter.format(date);
        "}),
        TestAction::assert_eq("result === '20/12/2020'", true),
    ]);
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2020, 11, 20, 3, 23, 16, 738));

            let formatter = new Intl.DateTimeFormat('en-GB', {
                dateStyle: 'full',
                timeStyle: 'long',
            });
            let result = formatter.format(date);
        "}),
        TestAction::assert_eq("result === 'Sunday, 20 December 2020 at 03:23:16'", true),
    ]);
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2020, 11, 20, 3, 23, 16, 738));

            let formatter = new Intl.DateTimeFormat('en-GB', {
                dateStyle: 'full',
                timeStyle: 'long',
                timeZone: 'Australia/Sydney',
            });
            let result = formatter.format(date);
        "}),
        TestAction::assert_eq("result === 'Sunday, 20 December 2020 at 14:23:16'", true),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn dtf_time_clip_boundaries() {
    run_test_actions([
        TestAction::run(indoc! {"
            const limit = 8.64e15;
            const dtf = new Intl.DateTimeFormat('en-GB', {
                dateStyle: 'long',
                timeZone: 'UTC',
            });
            const local = new Intl.DateTimeFormat('en-GB', {
                day: 'numeric', hour: 'numeric', minute: 'numeric', second: 'numeric',
                fractionalSecondDigits: 3, timeZone: '-01:00',
            });
        "}),
        TestAction::assert_eq("dtf.format(-limit)", js_string!("20 April 271822 BC")),
        TestAction::assert_eq(
            "dtf.formatToParts(limit).find(part => part.type === 'year').value",
            js_string!("275760"),
        ),
        TestAction::assert("dtf.formatRange(-limit, limit).includes('275760')"),
        TestAction::assert_eq("local.format(-limit + 1)", js_string!("19, 23:00:00.001")),
        TestAction::assert_native_error(
            "dtf.format(-limit - 1)",
            JsNativeErrorKind::Range,
            "formatted date cannot be NaN",
        ),
        TestAction::assert_native_error(
            "dtf.formatRange(0, limit + 1)",
            JsNativeErrorKind::Range,
            "formatted end date cannot be NaN",
        ),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn dtf_resolved_ethiopian_calendars() {
    run_test_actions([
        TestAction::run(indoc! {"
            function resolvedCalendar(calendar) {
                return new Intl.DateTimeFormat('en', { calendar }).resolvedOptions().calendar;
            }
        "}),
        TestAction::assert_eq("resolvedCalendar('ethioaa')", js_string!("ethioaa")),
        TestAction::assert_eq(
            "resolvedCalendar('ethiopic-amete-alem')",
            js_string!("ethioaa"),
        ),
        TestAction::assert_eq("resolvedCalendar('ethiopic')", js_string!("ethiopic")),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn date_to_locale_string() {
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2021, 3, 12, 6, 7));

            let result = date.toLocaleString('en-US', { dateStyle: 'short' });
        "}),
        TestAction::assert_eq("result === '4/12/21'", true),
    ]);
    run_test_actions([
        TestAction::run(indoc! {"
            // Setup date
            const date = new Date(Date.UTC(2021, 3, 12, 6, 7));

            let result = date.toLocaleString('en-US', { timeStyle: 'short' });
        "}),
        TestAction::assert_eq("result === '6:07\u{202f}AM'", true),
    ]);
}

#[cfg(feature = "intl_bundled")]
#[test]
fn dtf_ctor_observable_behavior() {
    run_test_actions([
        TestAction::run(indoc! {"
            const expected = [];

            const proxyConstructor = new Proxy(Intl.DateTimeFormat, {
              get(target, prop) {
                if (prop === 'prototype') {
                  expected.push('prototype-access');
                }
                return target[prop];
              }
            });

            try {
              new proxyConstructor('en', { timeZone: 'Invalid/Zone' });
            } catch (e) {
              expected.push('error-thrown');
            }
        "}),
        TestAction::assert_eq("expected.length === 2", true),
        TestAction::assert_eq("expected[0] === 'prototype-access'", true),
        TestAction::assert_eq("expected[1] === 'error-thrown'", true),
    ]);
}
