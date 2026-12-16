//! Enumeration of canonical identifiers for the Intl services.

use icu_calendar::preferences::{CalendarAlgorithm, HijriCalendarAlgorithm};
use icu_collator::{CollatorPreferences, preferences::CollationType};
use icu_datetime::DateTimeFormatterPreferences;
use icu_locale::langid;
use timezone_provider::SINGLETON_IANA_NORMALIZER;

use super::{
    Intl, ServicePreferences,
    number_format::{Currency, Unit, has_numbering_system},
};
use crate::{Context, JsArgs, JsResult, JsValue, builtins::Array, js_error, js_string};

impl Intl {
    /// [`Intl.supportedValuesOf ( key )`](https://tc39.es/ecma402/#sec-intl.supportedvaluesof)
    pub(super) fn supported_values_of(
        _: &JsValue,
        args: &[JsValue],
        context: &mut Context,
    ) -> JsResult<JsValue> {
        // 1. Let key be ? ToString(key).
        let key = args.get_or_undefined(0).to_string(context)?;
        let provider = context.intl_provider();

        // 2-8. The buffer provider supports lookups but not enumeration. Check
        // candidates using the same preferences as the corresponding constructors.
        let mut values: Vec<_> = match key.to_std_string_escaped().as_str() {
            "calendar" => CALENDARS
                .iter()
                .filter_map(|&calendar| {
                    let mut prefs = DateTimeFormatterPreferences::default();
                    prefs.calendar_algorithm = Some(calendar);
                    prefs.validate(&langid!("en"), provider);
                    prefs.calendar_algorithm.map(|ca| ca.as_str())
                })
                .collect(),
            "collation" => {
                // CLDR tailorings are locale-specific. Use a representative
                // locale for each type, excluding standard and search.
                [
                    (CollationType::Compat, langid!("ar")),
                    (CollationType::Dict, langid!("si")),
                    (CollationType::Ducet, langid!("und")),
                    (CollationType::Emoji, langid!("und")),
                    (CollationType::Eor, langid!("und")),
                    (CollationType::Phonebk, langid!("de")),
                    (CollationType::Phonetic, langid!("ln")),
                    (CollationType::Pinyin, langid!("zh")),
                    (CollationType::Searchjl, langid!("ko")),
                    (CollationType::Stroke, langid!("zh")),
                    (CollationType::Trad, langid!("es")),
                    (CollationType::Unihan, langid!("zh")),
                    (CollationType::Zhuyin, langid!("zh")),
                ]
                .into_iter()
                .filter_map(|(collation, locale)| {
                    let mut prefs = CollatorPreferences::default();
                    prefs.collation_type = Some(collation);
                    prefs.validate(&locale, provider);
                    prefs.collation_type.map(|co| co.as_str())
                })
                .collect()
            }
            "currency" => Currency::CODES.to_vec(),
            "numberingSystem" => NUMBERING_SYSTEMS
                .iter()
                .copied()
                .filter(|nu| has_numbering_system(nu, provider))
                .collect(),
            "timeZone" => {
                let zones = context.timezone_provider();
                SINGLETON_IANA_NORMALIZER
                    .normalized_identifiers
                    .iter()
                    .filter_map(|name| {
                        let id = zones.get(name.as_bytes()).ok()?;
                        // Only primary identifiers round-trip through canonicalization.
                        (zones.canonicalized(id).ok()? == id && zones.identifier(id).ok()? == name)
                            .then_some(name)
                    })
                    .collect()
            }
            "unit" => Unit::SANCTIONED_UNITS.to_vec(),
            _ => return Err(js_error!(RangeError: "invalid key for Intl.supportedValuesOf")),
        };

        // All identifiers are ASCII, so byte order is UTF-16 code unit order.
        values.sort_unstable();
        values.dedup();

        // 9. Return ! CreateArrayFromList(list).
        Ok(Array::create_array_from_list(
            values.into_iter().map(|value| js_string!(value).into()),
            context,
        )
        .into())
    }
}

const CALENDARS: &[CalendarAlgorithm] = {
    use HijriCalendarAlgorithm::{Civil, Tbla, Umalqura};

    &[
        CalendarAlgorithm::Buddhist,
        CalendarAlgorithm::Chinese,
        CalendarAlgorithm::Coptic,
        CalendarAlgorithm::Dangi,
        CalendarAlgorithm::Ethioaa,
        CalendarAlgorithm::Ethiopic,
        CalendarAlgorithm::Gregory,
        CalendarAlgorithm::Hebrew,
        CalendarAlgorithm::Indian,
        CalendarAlgorithm::Hijri(Some(Civil)),
        CalendarAlgorithm::Hijri(Some(Tbla)),
        CalendarAlgorithm::Hijri(Some(Umalqura)),
        CalendarAlgorithm::Iso8601,
        CalendarAlgorithm::Japanese,
        CalendarAlgorithm::Persian,
        CalendarAlgorithm::Roc,
    ]
};

// ECMA-402, Numbering Systems with Simple Digit Mappings (Unicode 17).
// https://tc39.es/ecma402/#table-numbering-systems
const NUMBERING_SYSTEMS: &[&str] = &[
    "adlm", "ahom", "arab", "arabext", "bali", "beng", "bhks", "brah", "cakm", "cham", "deva",
    "diak", "fullwide", "gara", "gong", "gonm", "gujr", "gukh", "guru", "hanidec", "hmng", "hmnp",
    "java", "kali", "kawi", "khmr", "knda", "krai", "lana", "lanatham", "laoo", "latn", "lepc",
    "limb", "mathbold", "mathdbl", "mathmono", "mathsanb", "mathsans", "mlym", "modi", "mong",
    "mroo", "mtei", "mymr", "mymrepka", "mymrpao", "mymrshan", "mymrtlng", "nagm", "newa", "nkoo",
    "olck", "onao", "orya", "osma", "outlined", "rohg", "saur", "segment", "shrd", "sind", "sinh",
    "sora", "sund", "sunu", "takr", "talu", "tamldec", "telu", "thai", "tibt", "tirh", "tnsa",
    "tols", "vaii", "wara", "wcho",
];

#[cfg(all(test, feature = "intl_bundled"))]
mod tests {
    use crate::{JsNativeErrorKind, TestAction, run_test_actions};
    use indoc::indoc;

    #[test]
    fn key_coercion() {
        run_test_actions([
            TestAction::assert_eq("Intl.supportedValuesOf.length", 1),
            TestAction::assert(
                "Intl.supportedValuesOf({toString() { return 'unit' }}).includes('meter')",
            ),
            TestAction::assert_opaque_error(
                "Intl.supportedValuesOf({toString() { throw 42 }})",
                42,
            ),
            TestAction::assert_native_error(
                "Intl.supportedValuesOf(Symbol())",
                JsNativeErrorKind::Type,
                "can't convert symbol to string",
            ),
            TestAction::assert_native_error(
                "Intl.supportedValuesOf('timezone')",
                JsNativeErrorKind::Range,
                "invalid key for Intl.supportedValuesOf",
            ),
            TestAction::assert_native_error(
                "Intl.supportedValuesOf()",
                JsNativeErrorKind::Range,
                "invalid key for Intl.supportedValuesOf",
            ),
        ]);
    }

    #[test]
    fn fresh_sorted_canonical_values() {
        run_test_actions([
            TestAction::assert(indoc! {"
                ['calendar', 'collation', 'currency', 'numberingSystem', 'timeZone', 'unit'].every(key => {
                    const values = Intl.supportedValuesOf(key);
                    return Array.isArray(values) && values !== Intl.supportedValuesOf(key)
                        && values.length > 0 && values.every((v, i) =>
                            typeof v === 'string' && (!i || values[i - 1] < v));
                })
            "}),
            TestAction::run("const zones = Intl.supportedValuesOf('timeZone')"),
            TestAction::assert(
                "['UTC', 'Etc/GMT+1', 'Asia/Kolkata'].every(z => zones.includes(z))",
            ),
            TestAction::assert(
                "['Etc/UTC', 'Etc/GMT', 'Asia/Calcutta', 'US/Eastern'].every(z => !zones.includes(z))",
            ),
            TestAction::assert("Intl.supportedValuesOf('unit').every(u => !u.includes('-per-'))"),
            TestAction::assert("Intl.supportedValuesOf('currency').includes('USD')"),
            TestAction::assert(
                "Intl.supportedValuesOf('collation').every(c => c !== 'standard' && c !== 'search')",
            ),
        ]);
    }

    #[test]
    fn currency_options() {
        run_test_actions([
            TestAction::run(
                "const money = currency => new Intl.NumberFormat('en', {style: 'currency', currency})",
            ),
            TestAction::assert(indoc! {"
                Intl.supportedValuesOf('currency').every(currency =>
                    money(currency).resolvedOptions().currency === currency)
            "}),
            TestAction::assert_eq("money('JPY').resolvedOptions().maximumFractionDigits", 0),
            TestAction::assert_eq("money('USD').resolvedOptions().minimumFractionDigits", 2),
            TestAction::assert_eq("money('KWD').resolvedOptions().minimumFractionDigits", 3),
            TestAction::assert_eq("money('CLF').resolvedOptions().minimumFractionDigits", 4),
            TestAction::assert("money('usd').format(1).includes('USD')"),
            TestAction::assert(
                "money('usd').formatToParts(1).some(p => p.type === 'currency' && p.value === 'USD')",
            ),
        ]);
    }

    #[test]
    fn formatter_options() {
        run_test_actions([
            TestAction::assert(indoc! {"
                Intl.supportedValuesOf('calendar').every(calendar =>
                    new Intl.DateTimeFormat('en', {calendar}).resolvedOptions().calendar === calendar)
            "}),
            TestAction::assert(indoc! {"
                Intl.supportedValuesOf('numberingSystem').every(numberingSystem =>
                    [Intl.NumberFormat, Intl.DateTimeFormat].every(ctor =>
                        new ctor('en', {numberingSystem}).resolvedOptions().numberingSystem === numberingSystem))
            "}),
            TestAction::assert(
                "new Intl.NumberFormat('en', {numberingSystem: 'thai'}).format(123) === '๑๒๓'",
            ),
        ]);
    }
}
