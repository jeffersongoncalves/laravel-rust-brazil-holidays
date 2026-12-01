//! Brazilian national holidays and business-day math for Laravel for Rust.
//!
//! Register [`BrazilHolidaysServiceProvider`] and take `Inject<BrazilHolidays>` anywhere:
//!
//! ```ignore
//! Application::configure().with_providers(|providers| {
//!     providers.add(laravel_rust_brazil_holidays::BrazilHolidaysServiceProvider);
//! })
//! ```

use std::collections::BTreeMap;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::time::civil::{Date, date};
use laravel::time::{ToSpan, Weekday};

/// Package config. Override it in the application's `with_config`:
/// `config.section_mut::<BrazilHolidaysConfig>().extra.push((9, 20, "Revolução Farroupilha".into()))`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BrazilHolidaysConfig {
    /// Treat federal "pontos facultativos" (Carnival Monday/Tuesday, Corpus Christi) as holidays.
    /// Env: `BRAZIL_HOLIDAYS_INCLUDE_OPTIONAL`.
    pub include_optional: bool,
    /// Extra yearly holidays (state/municipal) as `(month, day, name)`.
    pub extra: Vec<(i8, i8, String)>,
}

/// Computes holidays and business days.
#[derive(Debug, Clone, Default)]
pub struct BrazilHolidays {
    config: BrazilHolidaysConfig,
}

impl BrazilHolidays {
    #[must_use]
    pub fn new(config: BrazilHolidaysConfig) -> Self {
        Self { config }
    }

    /// Holidays of the given year, sorted by date.
    #[must_use]
    pub fn for_year(&self, year: i16) -> BTreeMap<Date, String> {
        let easter = easter(year);
        let shift = |days: i32| {
            easter
                .checked_add(days.days())
                .expect("easter offset in range")
        };

        let mut holidays: BTreeMap<Date, String> = [
            (date(year, 1, 1), "Confraternização Universal"),
            (shift(-2), "Paixão de Cristo"),
            (date(year, 4, 21), "Tiradentes"),
            (date(year, 5, 1), "Dia do Trabalho"),
            (date(year, 9, 7), "Independência do Brasil"),
            (date(year, 10, 12), "Nossa Senhora Aparecida"),
            (date(year, 11, 2), "Finados"),
            (date(year, 11, 15), "Proclamação da República"),
            (date(year, 12, 25), "Natal"),
        ]
        .into_iter()
        .map(|(day, name)| (day, name.to_owned()))
        .collect();

        // Lei 14.759/2023
        if year >= 2024 {
            holidays.insert(
                date(year, 11, 20),
                "Dia Nacional de Zumbi e da Consciência Negra".into(),
            );
        }

        if self.config.include_optional {
            holidays.insert(shift(-48), "Carnaval".into());
            holidays.insert(shift(-47), "Carnaval".into());
            holidays.insert(shift(60), "Corpus Christi".into());
        }

        for (month, day, name) in &self.config.extra {
            // ponytail: invalid dates (e.g. 02-29 off leap years) are skipped silently.
            if let Ok(day) = Date::new(year, *month, *day) {
                holidays.insert(day, name.clone());
            }
        }

        holidays
    }

    #[must_use]
    pub fn is_holiday(&self, day: Date) -> bool {
        self.for_year(day.year()).contains_key(&day)
    }

    #[must_use]
    pub fn is_business_day(&self, day: Date) -> bool {
        !matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday) && !self.is_holiday(day)
    }

    /// Move forward (or backward, when `days` is negative) the given number of business days.
    #[must_use]
    pub fn add_business_days(&self, mut day: Date, days: i32) -> Date {
        let step = days.signum().days();
        let mut left = days.unsigned_abs();
        while left > 0 {
            day = day.checked_add(step).expect("date in range");
            if self.is_business_day(day) {
                left -= 1;
            }
        }
        day
    }
}

/// Easter Sunday (Anonymous Gregorian algorithm).
#[must_use]
pub fn easter(year: i16) -> Date {
    let y = i32::from(year);
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    #[allow(clippy::cast_possible_truncation)]
    date(year, month as i8, day as i8)
}

/// Sets [`BrazilHolidaysConfig`] from the environment and registers a shared [`BrazilHolidays`].
pub struct BrazilHolidaysServiceProvider;

impl ServiceProvider for BrazilHolidaysServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(BrazilHolidaysConfig {
            include_optional: env.get("BRAZIL_HOLIDAYS_INCLUDE_OPTIONAL").unwrap_or(false),
            extra: Vec::new(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<BrazilHolidaysConfig>().clone();
        app.instance(BrazilHolidays::new(config));
    }
}
