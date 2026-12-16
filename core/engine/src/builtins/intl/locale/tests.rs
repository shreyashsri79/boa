use icu_decimal::provider::DecimalSymbolsV1;
use icu_locale::{
    Locale, extensions_unicode_key as key, extensions_unicode_value as value, locale,
    preferences::extensions::unicode::keywords::NumberingSystem,
};
use icu_plurals::provider::PluralsCardinalV1;
use icu_provider::{
    DataIdentifierBorrowed, DataLocale, DataProvider, DataRequest, DataRequestMetadata,
    DryDataProvider,
    prelude::icu_locale_core::{LanguageIdentifier, extensions::unicode},
};

use crate::{
    JsNativeErrorKind, TestAction,
    builtins::intl::{
        Service, ServicePreferences,
        locale::{default_locale, resolve_locale},
        options::{IntlOptions, LocaleMatcher},
    },
    context::icu::IntlProvider,
    js_string, run_test_actions,
};

#[test]
fn first_day_of_week() {
    run_test_actions([
        TestAction::assert("new Intl.Locale('en').firstDayOfWeek === undefined"),
        TestAction::assert("new Intl.Locale('en-u-fw-WED').firstDayOfWeek === 'wed'"),
        TestAction::assert("new Intl.Locale('en', { firstDayOfWeek: 0 }).firstDayOfWeek === 'sun'"),
        TestAction::run(indoc::indoc! {"
            const order = [];
            const locale = new Intl.Locale('en-u-fw-mon', {
                get collation() { order.push('co'); },
                get firstDayOfWeek() {
                    order.push('fw');
                    return { toString() { order.push('toString'); return '7'; } };
                },
                get hourCycle() { order.push('hc'); },
            });
        "}),
        TestAction::assert("order.join() === 'co,fw,toString,hc'"),
        TestAction::assert("locale.toString() === 'en-u-fw-sun'"),
        TestAction::assert_native_error(
            "new Intl.Locale('en', { firstDayOfWeek: 'mo' })",
            JsNativeErrorKind::Range,
            "nonterminal `type` must be at least 3 characters long",
        ),
    ]);
}

#[test]
fn get_canonical_locales_measurement_system_alias() {
    run_test_actions([
        TestAction::assert_eq(
            "Intl.getCanonicalLocales('und-u-ms-imperial')[0]",
            js_string!("und-u-ms-uksystem"),
        ),
        TestAction::assert_eq(
            "Intl.getCanonicalLocales('en-u-ca-imperial-ms-metric')[0]",
            js_string!("en-u-ca-imperial-ms-metric"),
        ),
    ]);
}

#[test]
fn locale_measurement_system_alias() {
    run_test_actions([TestAction::assert_eq(
        "new Intl.Locale('und-u-ms-imperial').toString()",
        js_string!("und-u-ms-uksystem"),
    )]);
}

#[derive(Debug, Copy, Clone)]
struct TestPreferences {
    nu: Option<NumberingSystem>,
}

impl From<&Locale> for TestPreferences {
    fn from(value: &Locale) -> Self {
        Self {
            nu: value
                .extensions
                .unicode
                .keywords
                .get(&unicode::key!("nu"))
                .and_then(|nu| NumberingSystem::try_from(nu.clone()).ok()),
        }
    }
}

impl ServicePreferences for TestPreferences {
    fn validate(&mut self, id: &LanguageIdentifier, provider: &IntlProvider) {
        if self.nu.is_some() {
            return;
        }

        let locale = &DataLocale::from(id);
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_locale(locale),
            metadata: DataRequestMetadata::default(),
        };
        let data = DataProvider::<DecimalSymbolsV1>::load(provider, req).unwrap();
        let preferred = data.payload.get().numsys();
        self.nu = Some(
            NumberingSystem::try_from(unicode::Value::try_from_str(preferred).unwrap()).unwrap(),
        );
    }

    fn as_unicode(&self) -> unicode::Unicode {
        let mut exts = unicode::Unicode::new();
        if let Some(nu) = self.nu {
            exts.keywords.set(unicode::key!("nu"), nu.into());
        }
        exts
    }

    fn extended(&self, other: &Self) -> Self {
        let mut result = *self;
        if result.nu.is_none() {
            result.nu = other.nu;
        }
        result
    }

    fn intersection(&self, other: &Self) -> Self {
        let mut inter = *self;
        if inter.nu != other.nu {
            inter.nu.take();
        }
        inter
    }
}

struct TestService;

impl Service for TestService {
    type LangMarker = PluralsCardinalV1;

    type Preferences = TestPreferences;
}

#[test]
fn locale_resolution() {
    let provider = IntlProvider::try_new_buffer(boa_icu_provider::buffer());
    let mut default = default_locale(provider.locale_canonicalizer().unwrap());
    default = <IntlProvider as DryDataProvider<<TestService as Service>::LangMarker>>::dry_load(
        &provider,
        DataRequest {
            id: DataIdentifierBorrowed::for_locale(&default.clone().into()),
            metadata: {
                let mut md = DataRequestMetadata::default();
                md.silent = true;
                md
            },
        },
    )
    .unwrap()
    .locale
    .map_or(default, DataLocale::into_locale);

    default
        .extensions
        .unicode
        .keywords
        .set(key!("nu"), value!("latn"));

    // test lookup
    let mut options = IntlOptions {
        matcher: LocaleMatcher::Lookup,
        preferences: TestPreferences {
            nu: Some(NumberingSystem::try_from(value!("latn")).unwrap()),
        },
    };
    let locale = resolve_locale::<TestService>([], &mut options, &provider).unwrap();
    assert_eq!(locale, default);

    // test best fit
    let mut options = IntlOptions {
        matcher: LocaleMatcher::BestFit,
        preferences: TestPreferences {
            nu: Some(NumberingSystem::try_from(value!("latn")).unwrap()),
        },
    };

    let locale = resolve_locale::<TestService>([], &mut options, &provider).unwrap();
    assert_eq!(locale, default);

    // requested: [es-ES]
    let mut options = IntlOptions {
        matcher: LocaleMatcher::Lookup,
        preferences: TestPreferences { nu: None },
    };

    let locale =
        resolve_locale::<TestService>([locale!("bn-Arab")], &mut options, &provider).unwrap();
    assert_eq!(locale, "bn-u-nu-beng".parse().unwrap());
}

#[test]
fn get_canonical_locales_collation_strength() {
    run_test_actions([
        TestAction::assert_eq(
            "Intl.getCanonicalLocales('und-u-ks-primary')[0]",
            js_string!("und-u-ks-level1"),
        ),
        TestAction::assert_eq(
            "Intl.getCanonicalLocales('und-u-ks-tertiary')[0]",
            js_string!("und-u-ks-level3"),
        ),
    ]);
}

#[test]
fn locale_collation_strength() {
    run_test_actions([
        TestAction::assert_eq(
            "new Intl.Locale('und-u-ks-primary').toString()",
            js_string!("und-u-ks-level1"),
        ),
        TestAction::assert_eq(
            "new Intl.Locale('und-u-ks-tertiary').toString()",
            js_string!("und-u-ks-level3"),
        ),
    ]);
}
